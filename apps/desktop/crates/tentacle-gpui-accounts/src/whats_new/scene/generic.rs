//! Le TABLEAU COMMUN : la scène d'une nouveauté d'une version PASSÉE. Leurs vignettes montraient une app qui
//! n'existe plus ; trois de nos affiches se lèvent à leur place, jamais les mêmes d'une nouveauté à l'autre.
use gpui::{AnyElement, IntoElement, Styled};

use super::art::{FILMS, Framing, picture};
use super::faux::{alpha, veil};
use super::stage::{Motion, Stage, palette_of};

pub static STEPS: &[u32] = &[450, 2800];
const CARD: (f32, f32) = (132.0, 198.0);
const GAP: f32 = 22.0;

/// Le premier film du tableau de cette scène. PUR.
pub fn first_film(scene: &str) -> usize {
    let sum = scene
        .bytes()
        .fold(7usize, |sum, byte| sum * 31 % 9973 + usize::from(byte));
    sum % FILMS.len()
}

pub fn tableau(stage: &Stage, scene: &str) -> Vec<AnyElement> {
    let first = first_film(scene);
    // Trois teintes éloignées : la page prend celle du milieu.
    let films = [first, (first + 5) % FILMS.len(), (first + 9) % FILMS.len()];
    let p = palette_of(FILMS[films[1]].skin);
    let corner = stage.s(stage.corner());
    let mut out: Vec<AnyElement> = vec![
        stage
            .place(0.0, 0.0, 640.0, 360.0)
            .rounded(corner)
            .bg(p.surface_0)
            .into_any_element(),
        stage
            .place(0.0, 0.0, 640.0, 360.0)
            .rounded(corner)
            .bg(veil(20.0, alpha(p.accent, 0.0), alpha(p.accent, 0.22)))
            .into_any_element(),
    ];
    let (w, h) = CARD;
    for (rank, film) in films.into_iter().enumerate() {
        let here = stage.arrive(1, rank as f32 * 90.0, Motion::Spring);
        let x = 320.0 - w * 1.5 - GAP + rank as f32 * (w + GAP);
        let y = 81.0 - if rank == 1 { 14.0 } else { 0.0 } + 22.0 * (1.0 - here);
        let card = picture(stage, film, (x, y, w, h), 11.0, Framing::REST);
        out.push(card.opacity(here.clamp(0.0, 1.0)).into_any_element());
    }
    out
}
