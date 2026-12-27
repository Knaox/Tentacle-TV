//! LE RUBAN d'un film, sa part PURE : deux cents couleurs, du premier plan au générique, d'après ses vignettes.
//!
//! Chaque colonne est relevée (`lift`) : une moyenne d'image est toujours boueuse.

use super::lift;

/// Les colonnes d'un ruban.
pub const COLUMNS: usize = 200;

/// Les couleurs d'un ruban, de gauche à droite.
pub type Strip = [[u8; 3]; COLUMNS];

/// Une vignette encore inconnue.
pub const UNKNOWN: [u8; 3] = [0, 0, 0];

/// La vignette est-elle d'un noir absolu : une case de REMPLISSAGE, au bout de la dernière planche ?
pub fn is_filler(rgb: [u8; 3]) -> bool {
    rgb.iter().all(|v| *v <= 2)
}

/// Un ruban d'après le film : `frames` est la couleur de chacune de ses vignettes. Ce qui manque
/// encore vient de `rest` (le ruban de l'image), assourdi : on voit ce qui est du film.
pub fn from_reel(frames: &[[u8; 3]], rest: Option<&Strip>) -> Strip {
    std::array::from_fn(|column| {
        let from = column * frames.len() / COLUMNS;
        let to = ((column + 1) * frames.len() / COLUMNS).max(from + 1).min(frames.len());
        let known = frames
            .get(from..to)
            .unwrap_or_default()
            .iter()
            .filter(|frame| **frame != UNKNOWN);
        let (mut sum, mut count) = ([0.0f32; 3], 0.0f32);
        for frame in known {
            for (slot, value) in sum.iter_mut().zip(frame) {
                *slot += f32::from(*value);
            }
            count += 1.0;
        }
        if count > 0.0 {
            lift(sum.map(|v| v / count), 1.12, 0.0)
        } else {
            rest.map_or([96, 96, 100], |rest| rest[column].map(|v| (f32::from(v) * 0.7) as u8))
        }
    })
}
