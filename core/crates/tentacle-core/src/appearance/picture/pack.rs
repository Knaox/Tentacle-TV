//! Ce qu'on GARDE d'une image : sa peau et son ton, en quelques octets (la base d'un téléphone, la petite
//! table du bureau). ⚠️ Un format ou une règle qui change oublie ce qui était gardé : `RULE` (`memory.rs`),
//! et l'en-tête des tables du bureau. PUR.
use super::super::skin::Skin;
use super::tints::TINTS;
use super::tone::Tone;

/// Une peau en cinq entiers.
pub const SKIN_BYTES: usize = 10;
pub const TONE_BYTES: usize = 5 + TINTS * 3;

const SCALES: [f32; 5] = [100.0, 10_000.0, 100.0, 10_000.0, 10_000.0];

pub fn pack_skin(skin: Skin) -> [u8; SKIN_BYTES] {
    let raw = [skin.hue, skin.chroma, skin.key_hue, skin.key_chroma, skin.key_light];
    let mut out = [0; SKIN_BYTES];
    for ((slot, value), scale) in out.as_chunks_mut::<2>().0.iter_mut().zip(raw).zip(SCALES) {
        *slot = ((value * scale).round() as u16).to_le_bytes();
    }
    out
}

pub fn unpack_skin(bytes: [u8; SKIN_BYTES]) -> Skin {
    let fields = bytes.as_chunks::<2>().0;
    let [hue, chroma, key_hue, key_chroma, key_light] =
        std::array::from_fn(|i| f32::from(u16::from_le_bytes(fields[i])) / SCALES[i]);
    Skin::new(hue, chroma, key_hue, key_chroma, key_light).clamped()
}

pub fn pack_tone(tone: &Tone) -> [u8; TONE_BYTES] {
    let mut out = [0; TONE_BYTES];
    let hue = tone.hue.map_or(u16::MAX, |hue| (hue * 100.0) as u16);
    out[..2].copy_from_slice(&hue.to_le_bytes());
    out[2..4].copy_from_slice(&((tone.light * 10_000.0) as u16).to_le_bytes());
    out[5..].copy_from_slice(tone.tints.as_flattened());
    out
}

pub fn unpack_tone(bytes: &[u8; TONE_BYTES]) -> Tone {
    let short = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let mut tints = [[0; 3]; TINTS];
    tints.as_flattened_mut().copy_from_slice(&bytes[5..]);
    Tone {
        hue: Some(short(0))
            .filter(|raw| *raw != u16::MAX)
            .map(|raw| f32::from(raw) / 100.0),
        light: f32::from(short(2)) / 10_000.0,
        tints,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packed_skin_is_the_same_to_the_eye() {
        for skin in [Skin::BRAND, Skin::new(359.98, 0.1, 0.0, 0.2, 0.93)] {
            let back = unpack_skin(pack_skin(skin));
            assert!((back.hue - skin.hue).abs() < 0.02 && (back.key_light - skin.key_light).abs() < 0.001);
            assert!((back.chroma - skin.chroma).abs() < 0.001 && (back.key_chroma - skin.key_chroma).abs() < 0.001);
        }
    }

    #[test]
    fn a_packed_tone_is_the_same_to_the_eye() {
        for hue in [None, Some(359.4), Some(0.0)] {
            let tone = Tone {
                hue,
                light: 0.4321,
                tints: [[1, 128, 255]; TINTS],
            };
            let back = unpack_tone(&pack_tone(&tone));
            assert_eq!(back.hue.is_some(), hue.is_some());
            assert!((back.hue.unwrap_or(0.0) - hue.unwrap_or(0.0)).abs() < 0.02);
            assert!((back.light - tone.light).abs() < 0.001);
            assert_eq!(back.tints, tone.tints);
        }
    }
}
