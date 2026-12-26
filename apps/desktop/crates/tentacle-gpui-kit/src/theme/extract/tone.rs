//! LE TON D'UNE AFFICHE, retenu sur le disque (`disk_table`) : une affiche ne se lit qu'une fois, d'un
//! lancement à l'autre. La couleur que l'œil en retient est une règle du moteur (`picture::tone_of`).
//!
//! ```ignore
//! extract::tone_of(&affiche)                                   // tout de suite, si elle a déjà été vue
//! self.reading = extract::tones(affiches, cx, |lues, cx| …);   // le reste, au fil de l'eau
//! ```
use std::path::PathBuf;

use tentacle_client::appearance::picture::{TONE_BYTES, Tone, pack_tone, tone_of, unpack_tone};

use crate::disk_table::Table;

/// ⚠️ L'en-tête change avec la règle : les tons d'avant sont oubliés, et relus. Vingt mille : un peu plus d'un Mo.
static TONES: Table<TONE_BYTES> = Table::new(b"TON1", 20_000);

pub(super) fn set_file(path: PathBuf) {
    TONES.set_file(path);
}

pub(super) fn get(key: u64) -> Option<Tone> {
    TONES.get(key).as_ref().map(unpack_tone)
}

pub(super) fn contains(key: u64) -> bool {
    TONES.contains(key)
}

/// Tire et retient le ton d'une image réduite. Écrit sur le disque : jamais sur le fil de l'interface.
pub(super) fn learn(key: u64, sample: &[[u8; 4]], side: usize) {
    if let Some(tone) = tone_of(sample, side) {
        TONES.put(key, pack_tone(&tone));
    }
}
