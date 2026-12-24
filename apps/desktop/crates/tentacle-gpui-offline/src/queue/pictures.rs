//! LES IMAGES des titres en route et gardés : celle du disque dès qu'elle y est (`meta/<id>/`), sinon celle du
//! serveur — un titre qui attend son tour n'a encore rien sur le disque. Une adresse se demande une fois.
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::Context;
use tentacle_client::OfflineListEntry;
use tentacle_gpui_kit::{connectivity, engine};

use super::{Queue, QueueNews};
use crate::ask;
use crate::catalog::data;

/// Les à-côtés d'un transfert arrivent après le média : une image absente se recherche encore, pas à chaque rendu.
const RETRY: Duration = Duration::from_secs(5);

/// Quelle image d'un titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Art {
    /// L'affiche d'un film, celle de la série d'un épisode.
    Poster,
    /// L'image 16:9 d'un titre : le décor d'un film, la vignette d'un épisode.
    Wide,
    /// Le décor plein cadre ; d'un épisode, celui de sa série.
    Scene,
}

type Found = (Option<String>, Instant);

#[derive(Default)]
pub struct Pictures {
    disk: RefCell<HashMap<(String, Art), Found>>,
    /// `None` : demandée, pas encore répondue, ou refusée.
    remote: HashMap<(String, Art), Option<String>>,
}

impl Pictures {
    pub fn on_disk(&self, entry: &OfflineListEntry, art: Art) -> Option<String> {
        let id = &entry.file.item_id;
        let key = (id.clone(), art);
        if let Some((url, at)) = self.disk.borrow().get(&key)
            && (url.is_some() || at.elapsed() < RETRY)
        {
            return url.clone();
        }
        let episode = entry.series_name.is_some();
        let url = match art {
            Art::Poster if episode => data::series_poster(id),
            Art::Poster => data::art(id, &["primary.jpg"]),
            Art::Wide if episode => data::art(id, &["primary.jpg", "backdrop.jpg"]),
            Art::Wide => data::art(id, &["backdrop.jpg", "primary.jpg"]),
            Art::Scene => data::art(id, &["backdrop.jpg"]),
        };
        self.disk.borrow_mut().insert(key, (url.clone(), Instant::now()));
        url
    }

    /// L'image du disque, sinon celle du serveur — sauf si la photo du titre est finie sans elle : il n'en a pas.
    pub fn of(&self, entry: &OfflineListEntry, art: Art) -> Option<String> {
        self.on_disk(entry, art).or_else(|| {
            let remote = self.remote.get(&(entry.file.item_id.clone(), art)).cloned().flatten()?;
            (!data::photographed(&entry.file.item_id)).then_some(remote)
        })
    }

    /// Un titre est entré ou sorti : le disque se relit.
    pub fn forget_disk(&mut self) {
        self.disk.borrow_mut().clear();
    }
}

/// Le titre et la sorte d'image à demander au serveur.
fn wanted(entry: &OfflineListEntry, art: Art) -> (String, &'static str, f64) {
    let own = entry.file.item_id.clone();
    let series = entry.series_id.clone();
    match (art, series) {
        (Art::Poster, Some(series)) => (series, "Primary", 400.0),
        (Art::Poster, None) => (own, "Primary", 400.0),
        (Art::Wide, Some(_)) => (own, "Primary", 480.0),
        (Art::Wide, None) => (own, "Backdrop", 480.0),
        (Art::Scene, series) => (series.unwrap_or(own), "Backdrop", 1920.0),
    }
}

impl Queue {
    /// Demande au serveur l'image que le disque n'a pas encore ; hors ligne, elle attendra.
    pub fn want(&mut self, entry: &OfflineListEntry, art: Art, cx: &mut Context<Self>) {
        let key = (entry.file.item_id.clone(), art);
        if self.pictures.remote.contains_key(&key)
            || self.pictures.on_disk(entry, art).is_some()
            || connectivity::offline(cx)
        {
            return;
        }
        self.pictures.remote.insert(key.clone(), None);
        let (id, kind, width) = wanted(entry, art);
        let client = engine::client(cx);
        cx.spawn(async move |queue, cx| {
            let url = ask::image_url(client, id, kind, width).await;
            queue
                .update(cx, |queue, cx| {
                    let found = url.is_some();
                    queue.pictures.remote.insert(key, url);
                    if found {
                        cx.emit(QueueNews::Progress);
                    }
                })
                .ok();
        })
        .detach();
    }
}
