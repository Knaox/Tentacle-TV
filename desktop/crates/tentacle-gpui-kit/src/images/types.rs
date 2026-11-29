//! Les petits types du cache des images : état d'une image, compteurs, clé.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

use gpui::RenderImage;

/// Ce qu'une boîte d'image sait de son image (fondu, squelette, repli).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImageStatus {
    Unknown,
    Loading,
    Ready { since: Instant, fade: bool },
    Failed,
}

/// Compteurs pour le banc et le rapport.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageStats {
    pub entries: usize,
    /// Pixels des images prêtes (leur place dans l'atlas, hors perte).
    pub decoded_bytes: usize,
    /// Dont la copie processeur est encore gardée.
    pub cpu_bytes: usize,
    pub in_use_bytes: usize,
    pub encoded_bytes: usize,
    /// Chargements lancés (réseau ou redécodage), dont ceux demandés par un
    /// `img(…)` — qui gardent la copie processeur et ne se relâchent pas hors
    /// champ : à passer par `ImageBox` quand c'est possible.
    pub loads: u64,
    pub img_loads: u64,
    pub evictions: u64,
}

pub fn key_of(uri: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    uri.hash(&mut hasher);
    hasher.finish()
}

pub fn bytes_of(image: &RenderImage) -> usize {
    let size = image.size(0);
    size.width.0.max(0) as usize * size.height.0.max(0) as usize * 4
}
