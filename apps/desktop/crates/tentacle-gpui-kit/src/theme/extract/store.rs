//! Les peaux déjà tirées, en mémoire et sur le disque (`disk_table`) : une image ne se lit qu'une
//! fois, d'un lancement à l'autre. Vingt mille au plus : 360 Ko sur le disque.
use std::path::PathBuf;

use crate::disk_table::Table;
use crate::theme::Skin;

/// Une peau en cinq entiers.
const SIZE: usize = 10;
/// ⚠️ L'en-tête change avec la règle (`pick.rs`) : les peaux d'avant sont oubliées, et relues.
static SKINS: Table<SIZE> = Table::new(b"MUE3", 20_000);

const SCALES: [f32; 5] = [100.0, 10_000.0, 100.0, 10_000.0, 10_000.0];

fn pack(skin: Skin) -> [u8; SIZE] {
    let raw = [skin.hue, skin.chroma, skin.key_hue, skin.key_chroma, skin.key_light];
    let mut out = [0; SIZE];
    for ((slot, value), scale) in out.as_chunks_mut::<2>().0.iter_mut().zip(raw).zip(SCALES) {
        *slot = ((value * scale).round() as u16).to_le_bytes();
    }
    out
}

fn unpack(bytes: [u8; SIZE]) -> Skin {
    let fields = bytes.as_chunks::<2>().0;
    let [hue, chroma, key_hue, key_chroma, key_light] =
        std::array::from_fn(|i| f32::from(u16::from_le_bytes(fields[i])) / SCALES[i]);
    Skin::new(hue, chroma, key_hue, key_chroma, key_light).clamped()
}

/// Pose le fichier (une fois, au lancement).
pub(super) fn set_file(path: PathBuf) {
    SKINS.set_file(path);
}

pub(super) fn get(key: u64) -> Option<Skin> {
    SKINS.get(key).map(unpack)
}

/// Les dernières peaux arrivées, la plus récente d'abord.
pub(super) fn latest(count: usize) -> Vec<Skin> {
    SKINS.latest(count).into_iter().map(unpack).collect()
}

/// Retient une peau. Écrit sur le disque : jamais sur le fil de l'interface.
pub(super) fn put(key: u64, skin: Skin) {
    SKINS.put(key, pack(skin));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packed_skin_is_the_same_to_the_eye() {
        for skin in [Skin::BRAND, Skin::new(359.98, 0.1, 0.0, 0.2, 0.93)] {
            let back = unpack(pack(skin));
            assert!((back.hue - skin.hue).abs() < 0.02 && (back.key_light - skin.key_light).abs() < 0.001);
            assert!((back.chroma - skin.chroma).abs() < 0.001 && (back.key_chroma - skin.key_chroma).abs() < 0.001);
        }
    }
}
