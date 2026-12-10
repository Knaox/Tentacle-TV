//! Le TABLEAU COMMUN : la scène d'une nouveauté d'avant (registre d'Electron) que le bureau GPUI
//! ne dessine pas encore — trois vraies affiches de la bibliothèque qui se lèvent l'une après
//! l'autre, sur un halo de la marque. Jamais le cadre vide d'avant.
use gpui::{AnyElement, IntoElement, Styled, linear_color_stop, linear_gradient};

use super::faux::{alpha, poster};
use super::stage::Stage;

// `static`, pas `const` : l'essai de `mod.rs` reconnaît le tableau à son ADRESSE (`ptr::eq`), et
// deux lectures d'une `const` n'en garantissent pas une seule (vu en passant à Rust 1.100).
pub static STEPS: &[u32] = &[500, 2800];
const CARD: f32 = 104.0;

pub fn tableau(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let mut out: Vec<AnyElement> = vec![
        stage
            .place(0.0, 0.0, 640.0, 360.0)
            .bg(linear_gradient(
                160.0,
                linear_color_stop(alpha(p.brand, 0.22), 0.0),
                linear_color_stop(alpha(p.brand_accent, 0.08), 1.0),
            ))
            .into_any_element(),
    ];
    for index in 0..3 {
        let lift = stage.stagger(1, index, 110.0);
        let x = 320.0 - CARD * 1.5 - 18.0 + index as f32 * (CARD + 18.0);
        let y = 102.0 - if index == 1 { 16.0 } else { 0.0 } + 18.0 * (1.0 - lift);
        out.push(poster(stage, index, x, y, CARD).opacity(lift).into_any_element());
    }
    out
}
