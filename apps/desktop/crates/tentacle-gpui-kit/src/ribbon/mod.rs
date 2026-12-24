//! LE RUBAN : les couleurs du film, dans l'ordre, à la place de la barre de progression. La part vue
//! en plein, le reste en veilleuse, un trait à la position.
//!
//! ```ignore
//! Ribbon::new(RibbonSource::new(&item.id, item.image_url.as_deref())).progress(0.41)   // une reprise
//! Ribbon::new(source).look(RibbonLook::Full).progress(p).chapters(&[0.1, 0.4, 0.7])    // la fiche
//! Ribbon::new(source)                                                                   // tout en plein
//! ```
//! **D'où viennent ses couleurs.** Du film s'il est connu : chaque planche de vignettes que l'app
//! décode de toute façon donne les siennes au passage (`reel.rs`) — un titre qu'on reprend a, peu à
//! peu, son vrai ruban. À défaut, de son image, sans requête de plus. Rien ne se télécharge pour un
//! ruban, sauf si une page le demande : `complete` (une fiche dont le ruban est à l'écran).
//!
//! L'interrupteur « Ruban de couleurs » (`setting`) rend la barre de progression ordinaire.
mod reel;
pub mod setting;
mod strip;
mod view;

use std::path::Path;
use std::sync::Arc;

use gpui::{App, Global, RenderImage, SharedString, Task};

use crate::disk_table::{Table, fingerprint};
use crate::images::{self, render_image_from_bgra};
use crate::theme::extract;

pub use reel::Grid;
pub(crate) use reel::harvest;
pub use strip::{COLUMNS, Strip};
pub use view::{Raised, Ribbon, RibbonLook};

pub use strip::{ACROSS, Matter, ROWS};

const MATTER: usize = ROWS * ACROSS * 3;
/// La matière des images déjà décodées (`extract::learn`) : trois mille titres, 600 Ko.
static MATTERS: Table<MATTER> = Table::new(b"MAT1", 3_000);

/// Le titre d'un ruban : son identifiant Jellyfin (ses planches), et l'adresse de son image.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RibbonSource {
    item: SharedString,
    picture: Option<SharedString>,
}

impl RibbonSource {
    pub fn new(item: &str, picture: Option<&str>) -> Self {
        Self {
            item: item.to_owned().into(),
            picture: picture.map(|url| url.to_owned().into()),
        }
    }
}

/// Les fichiers du ruban, sous le dossier du cache. La coquille, une fois.
pub fn set_dir(cache: &Path) {
    MATTERS.set_file(cache.join("ribbon-matter.bin"));
    reel::set_dir(cache.join("ribbons"));
}

/// Dit la grille des planches d'un titre (le lecteur, avant de les montrer ; une fiche).
pub fn expect(item: &str, grid: Grid) {
    reel::expect(item, grid);
}

/// Une image vient d'être décodée : la matière du ruban de repli de son titre.
pub(crate) fn learn_picture(url: &str, sample: &[[u8; 4]], side: usize) {
    MATTERS.put(
        extract::key(url),
        strip::matter(sample, side)
            .as_flattened()
            .try_into()
            .unwrap_or([0; MATTER]),
    );
}

/// Les couleurs d'une affiche pour son trait dans un spectre (`theme::extract::tone`).
pub(crate) fn tints(sample: &[[u8; 4]], side: usize) -> [[u8; 3]; extract::TINTS] {
    strip::tints(sample, side)
}

pub(crate) fn knows_picture(url: &str) -> bool {
    MATTERS.contains(extract::key(url))
}

/// La matière d'une image déjà décodée ici : ses couleurs en `ROWS` rangées de `ACROSS` cases, de gauche à
/// droite puis de haut en bas, sur l'image ENTIÈRE (pas son cadrage à l'écran). `None` : pas encore vue. Ne lit
/// que la mémoire : bon au rendu.
pub fn matter_of(url: &str) -> Option<Matter> {
    let bytes = MATTERS.get(extract::key(url))?;
    bytes.as_chunks::<3>().0.try_into().ok()
}

/// Les couleurs d'un ruban, d'après ce qu'on sait déjà. Lit le disque : hors de l'interface.
fn compose(source: &RibbonSource) -> Option<Strip> {
    let picture = source.picture.as_ref().and_then(|url| {
        let matter = matter_of(url)?;
        Some(strip::from_picture(&matter, fingerprint(&source.item)))
    });
    match reel::read(&source.item) {
        Some(frames) => Some(strip::from_reel(&frames, picture.as_ref())),
        None => picture,
    }
}

/// Un ruban prêt à peindre : une texture de `COLUMNS` × 1, avec un bord d'un texel tout autour (la
/// carte graphique lisse : sans lui, les bords du ruban prendraient les couleurs de sa voisine).
fn texture(strip: &Strip) -> Option<Arc<RenderImage>> {
    let row = strip
        .first()
        .into_iter()
        .chain(strip.iter())
        .chain(strip.last())
        .flat_map(|[r, g, b]| [*b, *g, *r, 255]);
    let row: Vec<u8> = row.collect();
    render_image_from_bgra(COLUMNS as u32 + 2, 3, row.repeat(3))
}

enum Slot {
    /// Demandé : ce qu'on montre d'ici là (l'ancien ruban d'un titre qui se relit), et la lecture en route.
    Reading(Option<Arc<RenderImage>>, #[allow(dead_code)] Task<()>),
    Ready(Option<Arc<RenderImage>>),
}

impl Slot {
    fn image(&self) -> Option<Arc<RenderImage>> {
        match self {
            Self::Ready(image) | Self::Reading(image, _) => image.clone(),
        }
    }
}

/// Les rubans montrés récemment.
#[derive(Default)]
struct Shown(Vec<(RibbonSource, Slot)>);

impl Global for Shown {}

const KEPT: usize = 160;

/// Le ruban d'un titre, s'il est prêt ; sinon demandé, et la vue `view` se redessine à son arrivée.
fn find(source: &RibbonSource, view: gpui::EntityId, cx: &mut App) -> Option<Arc<RenderImage>> {
    if let Some((_, slot)) = cx.default_global::<Shown>().0.iter().find(|(known, _)| known == source) {
        return slot.image();
    }
    let reading = reading(source, Some(view), cx);
    let shown = &mut cx.default_global::<Shown>().0;
    shown.push((source.clone(), Slot::Reading(None, reading)));
    if shown.len() > KEPT
        && let Some(image) = shown.remove(0).1.image()
    {
        cx.drop_image(image, None);
    }
    None
}

/// Lit un ruban, puis le met à la place de celui qu'on montrait. `view` : qui l'attend (sinon, tous).
fn reading(source: &RibbonSource, view: Option<gpui::EntityId>, cx: &mut App) -> Task<()> {
    let wanted = source.clone();
    cx.spawn(async move |cx| {
        let image = cx.update(|cx| read(&wanted, cx)).await;
        cx.update(|cx| {
            let shown = &mut cx.default_global::<Shown>().0;
            let before = shown
                .iter_mut()
                .find(|(known, _)| *known == wanted)
                .and_then(|(_, slot)| std::mem::replace(slot, Slot::Ready(image)).image());
            if let Some(before) = before {
                cx.drop_image(before, None);
            }
            match view {
                Some(view) => cx.notify(view),
                None => cx.refresh_windows(),
            }
        });
    })
}

fn read(source: &RibbonSource, cx: &App) -> Task<Option<Arc<RenderImage>>> {
    let known = source.clone();
    // L'image jamais décodée ici (une liste sans affiches) : ses octets, du cache ou du réseau.
    let picture = source.picture.clone().filter(|url| !knows_picture(url));
    let pixels = picture.map(|url| (images::pixels(&url, 64, cx), url));
    cx.background_executor().spawn(async move {
        if let Some(strip) = compose(&known) {
            return texture(&strip);
        }
        let (pixels, url) = pixels?;
        learn_picture(&url, pixels.await?.as_chunks::<4>().0, 64);
        texture(&compose(&known)?)
    })
}

/// Un titre a changé de couleurs (une planche moissonnée, une bobine complétée) : ses rubans se relisent, sous
/// CHAQUE image qui le montre (la bande de l'accueil et la fiche n'ont pas la même). Celui qu'on montrait reste
/// à l'écran jusque-là : rien ne clignote.
pub fn refresh(source: &RibbonSource, cx: &mut App) {
    let shown = &cx.default_global::<Shown>().0;
    let same: Vec<_> = shown
        .iter()
        .map(|(known, _)| known.clone())
        .filter(|known| known.item == source.item)
        .collect();
    for known in same {
        let reading = reading(&known, None, cx);
        let shown = &mut cx.default_global::<Shown>().0;
        if let Some((_, slot)) = shown.iter_mut().find(|(other, _)| *other == known) {
            *slot = Slot::Reading(slot.image(), reading);
        }
    }
}

/// Le ruban ENTIER d'un titre : lit ses planches une à une, après tout ce qui est à l'écran, sans les
/// garder. ⚠️ Environ 2 Mo par quart d'heure de film : pour une fiche dont le ruban est À L'ÉCRAN,
/// jamais pour une vignette. La tâche lâchée (la page quittée), le reste ne se lit pas ; ce qui est
/// lu l'est pour toujours. Rend vrai s'il y avait à lire.
pub fn complete(source: &RibbonSource, sheets: Vec<String>, grid: Grid, cx: &mut App) -> Task<bool> {
    expect(&source.item, grid);
    let source = source.clone();
    cx.spawn(async move |cx| {
        let item = source.item.clone();
        let known = cx.background_executor().spawn(async move { reel::read(&item) }).await;
        let per_sheet = (grid.columns * grid.rows) as usize;
        let missing = sheets.into_iter().enumerate().filter(|(index, _)| {
            let first = known.as_ref().and_then(|reel| reel.get(index * per_sheet));
            first.is_none_or(|frame| *frame == strip::UNKNOWN)
        });
        let mut read_some = false;
        for (_, url) in missing {
            read_some |= cx.update(|cx| images::sheet_aside(&url, cx)).await;
        }
        if read_some {
            cx.update(|cx| refresh(&source, cx));
        }
        read_some
    })
}
