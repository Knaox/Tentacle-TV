//! Les logos TIRÉS : lus et composés une fois hors de l'interface, gardés pour le retour, rendus à la carte
//! graphique quand d'autres les chassent.
use std::sync::Arc;

use gpui::{App, AppContext, Context, Entity, Global, ImageId, RenderImage, Rgba, Task, Window, px, size};

use super::bake;
use super::place::{Room, Shape, fit};
use super::read::{self, is_light};
use crate::images;

/// Une page, ce qu'elle vient de quitter, la bande de l'accueil : au-delà, le plus ancien s'en va.
const KEPT: usize = 14;
/// Une fenêtre qu'on étire ne retire le logo qu'au-delà de cet écart ; d'ici là, l'image s'étire.
const SLACK: (f32, f32) = (0.8, 1.04);

/// Un logo prêt.
#[derive(Clone)]
pub struct Logo {
    pub image: Arc<RenderImage>,
    pub shape: Shape,
    /// Sa taille en pixels, halos ôtés, et ce qu'ils débordent.
    pub pixels: (f32, f32),
    pub reach: f32,
}

/// Où en est un logo.
#[derive(Clone)]
pub enum Status {
    Coming,
    Ready(Logo),
    /// Absent, illisible, vide, trop petit : le titre s'écrit.
    Nothing,
}

/// Le même fichier sert à la fiche et au lecteur, sur du sombre et sur du clair : autant de tirages.
#[derive(Clone, PartialEq)]
struct Key {
    url: String,
    giant: bool,
    light: bool,
}

struct Entry {
    key: Key,
    status: Status,
    task: Option<Task<()>>,
    used: u64,
    /// Sa copie en mémoire vive est rendue : la carte graphique l'a.
    slim: bool,
}

#[derive(Default)]
pub struct Store {
    entries: Vec<Entry>,
    clock: u64,
}

struct Shared(Entity<Store>);

impl Global for Shared {}

pub fn shared(cx: &mut App) -> Entity<Store> {
    if let Some(shared) = cx.try_global::<Shared>() {
        return shared.0.clone();
    }
    let store = cx.new(|_| Store::default());
    cx.set_global(Shared(store.clone()));
    store
}

/// Ce qu'on veut d'un logo : sa place, l'échelle de l'écran, le fond et l'encre du lieu.
#[derive(Clone, Copy)]
pub struct Wanted {
    pub room: Room,
    pub scale: f32,
    pub ground: Rgba,
    pub ink: Rgba,
}

impl Store {
    /// Le logo de cette adresse, demandé s'il ne l'est pas encore, retiré s'il n'est plus à la bonne taille.
    pub fn ask(&mut self, url: &str, wanted: Wanted, window: Option<&mut Window>, cx: &mut Context<Self>) -> Status {
        self.clock += 1;
        let key = Key {
            url: url.to_owned(),
            giant: wanted.room.points >= 80.0,
            light: is_light(wanted.ground),
        };
        let index = match self.entries.iter().position(|entry| entry.key == key) {
            Some(index) => index,
            None => {
                self.forget_oldest(window, cx);
                self.entries.push(Entry {
                    key: key.clone(),
                    status: Status::Coming,
                    task: None,
                    used: 0,
                    slim: false,
                });
                let last = self.entries.len() - 1;
                self.entries[last].task = Some(draw(key.clone(), wanted, cx));
                last
            }
        };
        let entry = &mut self.entries[index];
        entry.used = self.clock;
        if let (Status::Ready(logo), None) = (&entry.status, &entry.task)
            && let Some(at) = fit(logo.shape, wanted.room, wanted.scale)
        {
            let stretch = f32::from(at.height) * wanted.scale / logo.pixels.1.max(1.0);
            if !(SLACK.0..=SLACK.1).contains(&stretch) {
                entry.task = Some(draw(key, wanted, cx));
            }
        }
        self.entries[index].status.clone()
    }

    /// Ce logo vient d'être peint : à la taille d'un titre géant sur un écran 4K, il pesait 3 à 5 Mo de mémoire vive,
    /// quatorze fois.
    pub fn painted(&mut self, image: ImageId, cx: &App) {
        for entry in &mut self.entries {
            if let Status::Ready(logo) = &mut entry.status
                && logo.image.id == image
            {
                images::painted(&mut logo.image, &mut entry.slim, cx);
            }
        }
    }

    fn forget_oldest(&mut self, window: Option<&mut Window>, cx: &mut Context<Self>) {
        if self.entries.len() < KEPT {
            return;
        }
        let oldest = (self.entries.iter().enumerate()).min_by_key(|(_, entry)| entry.used);
        if let Some(index) = oldest.map(|(index, _)| index)
            && let Status::Ready(logo) = self.entries.swap_remove(index).status
        {
            cx.drop_image(logo.image, window);
        }
    }

    fn settle(&mut self, key: &Key, logo: Option<Logo>, cx: &mut Context<Self>) {
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.key == *key) else {
            return;
        };
        entry.task = None;
        // Un retirage raté garde le logo qu'on a sous les yeux.
        if logo.is_none() && matches!(entry.status, Status::Ready(_)) {
            return;
        }
        entry.slim = false;
        let before = std::mem::replace(&mut entry.status, logo.map_or(Status::Nothing, Status::Ready));
        if let Status::Ready(before) = before {
            cx.drop_image(before.image, None);
        }
        cx.notify();
    }
}

/// Lit et tire le logo, hors de l'interface.
fn draw(key: Key, wanted: Wanted, cx: &mut Context<Store>) -> Task<()> {
    let bytes = images::bytes(&key.url, cx);
    cx.spawn(async move |store, cx| {
        let logo = match bytes.await {
            Some(bytes) => smol::unblock(move || make(&bytes, wanted)).await,
            None => None,
        };
        let _ = store.update(cx, |store, cx| store.settle(&key, logo, cx));
    })
}

fn make(bytes: &[u8], wanted: Wanted) -> Option<Logo> {
    let file = image::load_from_memory(bytes).ok()?.into_rgba8();
    let read = read::read(&file, wanted.ground)?;
    let at = fit(read.shape(), wanted.room, wanted.scale)?;
    let pixels = size(at.width * wanted.scale, at.height * wanted.scale).map(|v| v.max(px(1.0)).round());
    let (width, height) = (f32::from(pixels.width), f32::from(pixels.height));
    let inks = (wanted.ground, wanted.ink);
    let print = bake::print(&file, &read, (width as u32, height as u32), wanted.scale, inks);
    Some(Logo {
        image: images::render_image_from_bgra(print.width, print.height, print.bgra)?,
        shape: read.shape(),
        pixels: (width, height),
        reach: print.reach as f32,
    })
}
