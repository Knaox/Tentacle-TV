//! LE TON D'UNE AFFICHE : la couleur que l'œil en retient, pour ranger une bibliothèque en arc-en-ciel, et
//! quelques-unes de ses couleurs, pour son trait dans le spectre. Tiré hors de l'interface, retenu sur le
//! disque (`disk_table`) : une affiche ne se lit qu'une fois, d'un lancement à l'autre.
//!
//! ```ignore
//! extract::tone_of(&affiche)                                   // tout de suite, si elle a déjà été vue
//! self.reading = extract::tones(affiches, cx, |lues, cx| …);   // le reste, au fil de l'eau
//! ```
//! La PEAU (`skin_of`) cherche une belle page ; le ton cherche la couleur qui tient la place : une affiche
//! orange au titre bleu est orange. Les deux ne se remplacent pas.
use std::path::PathBuf;

use crate::disk_table::Table;
use crate::ribbon;
use crate::theme::oklch::{Lch, decode_table, lch_of_bytes};

/// Les couleurs gardées d'une affiche.
pub const TINTS: usize = 16;

const SIZE: usize = 5 + TINTS * 3;
/// ⚠️ L'en-tête change avec la règle : les tons d'avant sont oubliés, et relus. Vingt mille : un peu plus d'un Mo.
static TONES: Table<SIZE> = Table::new(b"TON1", 20_000);

const BINS: usize = 48;
const STEP: f32 = 360.0 / BINS as f32;
/// Sous cette intensité, un pixel n'a pas de couleur.
const GREY: f32 = 0.03;
/// Au-delà, une couleur plus vive ne pèse pas plus : c'est la surface qui compte, pas l'éclat d'un titre.
const VIVID: f32 = 0.11;
/// Sous cette part de couleur, rapportée à sa clarté, l'affiche est grise à l'œil (un noir et blanc au titre
/// rouge, une nuit presque sans teinte). Réglé sur les vingt-quatre affiches de la maquette.
const FAINT: f32 = 0.031;

/// Ce qu'on retient d'une affiche.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    /// La teinte (OKLCH, degrés) qui domine ; `None` : une affiche grise.
    pub hue: Option<f32>,
    /// Sa clarté moyenne, 0 à 1.
    pub light: f32,
    /// Ses couleurs, du haut vers le bas, relevées pour se lire dans un trait.
    pub tints: [[u8; 3]; TINTS],
}

/// Le ton d'une image réduite (RGBA, `side` × `side`). PUR.
pub(super) fn tone(sample: &[[u8; 4]], side: usize) -> Option<Tone> {
    let table = decode_table();
    let pixels: Vec<Lch> = (sample.iter().filter(|p| p[3] > 128))
        .map(|[r, g, b, _]| lch_of_bytes(*r, *g, *b, &table))
        .collect();
    if pixels.is_empty() {
        return None;
    }
    let count = pixels.len() as f32;
    let mut wheel = [0.0f32; BINS];
    for pixel in pixels.iter().filter(|p| p.chroma > GREY) {
        wheel[(pixel.hue.rem_euclid(360.0) / STEP) as usize % BINS] += weight(pixel);
    }
    let light = pixels.iter().map(|p| p.light).sum::<f32>() / count;
    let colour = wheel.iter().sum::<f32>() / count / light.max(0.05);
    let smooth: [f32; BINS] = std::array::from_fn(|i| {
        let side = |k: usize| wheel[(i + k) % BINS] + wheel[(i + BINS - k) % BINS];
        wheel[i] + side(1) * 0.75 + side(2) * 0.35
    });
    let top = (0..BINS).max_by(|a, b| smooth[*a].total_cmp(&smooth[*b])).unwrap_or(0);
    // La moyenne autour du sommet : deux affiches voisines ne tombent pas sur la même case.
    let (mut x, mut y) = (0.0f32, 0.0f32);
    for k in 0..5 {
        let bin = (top + BINS + k - 2) % BINS;
        let (sin, cos) = ((bin as f32 + 0.5) * STEP).to_radians().sin_cos();
        x += cos * wheel[bin];
        y += sin * wheel[bin];
    }
    Some(Tone {
        hue: (colour >= FAINT).then(|| y.atan2(x).to_degrees().rem_euclid(360.0)),
        light,
        tints: ribbon::tints(sample, side),
    })
}

/// Ce qu'un pixel pèse : son intensité (bornée), moins au bord du noir et du blanc, où l'œil ne la voit guère.
fn weight(p: &Lch) -> f32 {
    p.chroma.min(VIVID) * ((p.light - 0.16) / 0.24).clamp(0.0, 1.0) * ((1.02 - p.light) / 0.14).clamp(0.15, 1.0)
}

fn pack(tone: &Tone) -> [u8; SIZE] {
    let mut out = [0; SIZE];
    let hue = tone.hue.map_or(u16::MAX, |hue| (hue * 100.0) as u16);
    out[..2].copy_from_slice(&hue.to_le_bytes());
    out[2..4].copy_from_slice(&((tone.light * 10_000.0) as u16).to_le_bytes());
    out[5..].copy_from_slice(tone.tints.as_flattened());
    out
}

fn unpack(bytes: &[u8; SIZE]) -> Tone {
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

pub(super) fn set_file(path: PathBuf) {
    TONES.set_file(path);
}

pub(super) fn get(key: u64) -> Option<Tone> {
    TONES.get(key).as_ref().map(unpack)
}

pub(super) fn contains(key: u64) -> bool {
    TONES.contains(key)
}

/// Tire et retient le ton d'une image réduite. Écrit sur le disque : jamais sur le fil de l'interface.
pub(super) fn learn(key: u64, sample: &[[u8; 4]], side: usize) {
    if let Some(tone) = tone(sample, side) {
        TONES.put(key, pack(&tone));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: usize = 16;

    fn picture(at: impl Fn(usize) -> [u8; 4]) -> Vec<[u8; 4]> {
        (0..SIDE * SIDE).map(at).collect()
    }

    #[test]
    fn the_color_that_fills_the_poster_wins_over_a_vivid_corner() {
        // Une affiche orange, un titre bleu vif sur un huitième.
        let poster = picture(|i| {
            if i < SIDE * 2 {
                [20, 70, 230, 255]
            } else {
                [226, 88, 34, 255]
            }
        });
        let hue = tone(&poster, SIDE).and_then(|tone| tone.hue).unwrap();
        assert!((25.0..60.0).contains(&hue), "{hue}");
    }

    #[test]
    fn a_grey_poster_has_no_hue_even_with_a_red_stamp() {
        let poster = picture(|i| {
            if i < 3 {
                [200, 30, 30, 255]
            } else {
                let v = (i % 200) as u8;
                [v, v, v, 255]
            }
        });
        assert_eq!(tone(&poster, SIDE).unwrap().hue, None);
    }

    #[test]
    fn a_packed_tone_is_the_same_to_the_eye() {
        for hue in [None, Some(359.4), Some(0.0)] {
            let tone = Tone {
                hue,
                light: 0.4321,
                tints: [[1, 128, 255]; TINTS],
            };
            let back = unpack(&pack(&tone));
            assert_eq!(back.hue.is_some(), hue.is_some());
            assert!((back.hue.unwrap_or(0.0) - hue.unwrap_or(0.0)).abs() < 0.02);
            assert!((back.light - tone.light).abs() < 0.001);
            assert_eq!(back.tints, tone.tints);
        }
    }
}
