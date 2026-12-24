//! LES IMAGES DU PREMIER ÉCRAN, lues avant la fenêtre. L'app sait ce que l'accueil montrera (le miroir du
//! lancement) ; ses images sont sur le disque, décodées (`spill.rs`). Elles se lisaient une fois la première
//! image de l'interface dessinée, puis leurs boîtes mesurées. Ici, elles se lisent pendant qu'AppKit
//! s'installe : la première image les a déjà.
//!
//! Une liste de clés, tenue par l'accueil au repos (`note`) ; relue une fois au lancement (`read_ahead`), sur
//! un fil à part. Une image que l'écran ne demande pas est rendue peu après : rien de plus en mémoire que
//! ce que l'accueil charge de toute façon.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui::RenderImage;

use super::pipeline::{ImagePipeline, Slot};
use super::spill;
use super::types::bytes_of;

/// Le fichier de la liste, à côté des images.
const LIST: &str = "first-screen.txt";
/// Un premier écran au plus : son fond, ses vignettes.
const MOST: usize = 32;
const MOST_BYTES: usize = 48 * 1024 * 1024;
/// Ce qui n'a pas servi d'ici là ne servira plus.
const KEPT_FOR: Duration = Duration::from_secs(5);

/// Ce qui a été lu, et depuis quand.
struct Ready {
    since: Instant,
    images: HashMap<u64, Arc<RenderImage>>,
}

static READY: Mutex<Option<Ready>> = Mutex::new(None);

/// La liste → les clés. PUR, testé.
fn keys_of(text: &str) -> Vec<u64> {
    let keys = text
        .lines()
        .filter_map(|line| u64::from_str_radix(line.trim(), 16).ok());
    keys.take(MOST).collect()
}

/// Au tout début du lancement, avant la fenêtre : lit les images du premier écran d'avant.
pub fn read_ahead(dir: PathBuf) {
    let read = move || {
        let Ok(text) = std::fs::read_to_string(dir.join(LIST)) else {
            return;
        };
        for key in keys_of(&text) {
            if let Some(image) = spill::read_key(&dir, key)
                && let Ok(mut ready) = READY.lock()
            {
                let ready = ready.get_or_insert_with(|| Ready {
                    since: Instant::now(),
                    images: HashMap::new(),
                });
                ready.images.insert(key, image);
            }
        }
    };
    let _ = std::thread::Builder::new().name("premier-ecran".into()).spawn(read);
}

/// L'image de cette clé, si elle a été lue d'avance (une fois).
pub(super) fn take(key: u64) -> Option<Arc<RenderImage>> {
    READY.lock().ok()?.as_mut()?.images.remove(&key)
}

/// Toutes celles déjà lues.
fn take_all() -> Vec<(u64, Arc<RenderImage>)> {
    let Ok(mut ready) = READY.lock() else {
        return Vec::new();
    };
    ready
        .as_mut()
        .map(|ready| ready.images.drain().collect())
        .unwrap_or_default()
}

/// Rend ce que le premier écran n'a pas demandé.
fn let_go() {
    if let Ok(mut ready) = READY.lock()
        && (ready.as_ref()).is_some_and(|ready| ready.since.elapsed() >= KEPT_FOR)
    {
        *ready = None;
    }
}

impl ImagePipeline {
    /// À la toute première image de l'interface : ce qui est lu est PRÊT avant que la moindre boîte ne naisse.
    /// Sans cela, une boîte se mesurait, demandait à l'image d'après — et la deuxième image d'une fenêtre qui
    /// s'ouvre n'arrive qu'une centaine de millisecondes plus tard (macOS la dit visible, puis lance sa source
    /// d'images). Là d'emblée, elles n'arrivent pas : aucun fondu.
    pub(super) fn adopt_first_screen(&mut self) {
        for (key, image) in take_all() {
            self.seen.insert(key);
            let entry = self.arrived(image, false);
            self.entries.entry(key).or_insert(entry);
        }
    }

    /// À chaque purge : ce qui reste du lancement se rend ; et l'accueil au repos, en haut de page, dit quelles
    /// images il montre (`home` : il est à l'écran, posé).
    pub fn note_first_screen(&mut self, home: bool) {
        let_go();
        if !home || self.entries.values().any(|entry| matches!(entry.slot, Slot::Loading)) {
            return;
        }
        let Some(dir) = spill::dir() else { return };
        let mut shown: Vec<(u64, u64, usize)> = (self.entries.iter())
            .filter(|(_, entry)| entry.shown.is_some() && self.in_service(entry))
            .filter_map(|(key, entry)| match &entry.slot {
                Slot::Ready(image) => Some((entry.seq, *key, bytes_of(image))),
                _ => None,
            })
            .collect();
        shown.sort_unstable();
        let mut room = MOST_BYTES;
        let keys: Vec<u64> = (shown.into_iter().take(MOST))
            .take_while(|(_, _, bytes)| {
                let fits = *bytes <= room;
                room = room.saturating_sub(*bytes);
                fits
            })
            .map(|(_, key, _)| key)
            .collect();
        if keys.is_empty() || keys == self.first_screen {
            return;
        }
        write(dir, &keys);
        self.first_screen = keys;
    }
}

fn write(dir: &Path, keys: &[u64]) {
    let text: String = keys.iter().map(|key| format!("{key:016x}\n")).collect();
    let path = dir.join(LIST);
    smol::unblock(move || std::fs::write(path, text)).detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_list_reads_what_it_can() {
        assert_eq!(keys_of("00000000000000ff\n\nn'importe quoi\n10\n"), [255, 16]);
        assert_eq!(keys_of(&"1\n".repeat(500)).len(), MOST);
    }
}
