//! Le POUCE de défilement d'un cadre qui défile en lui-même — une feuille (la fiche d'un titre ouverte depuis
//! une page d'extension, L-12) : TOUJOURS visible tant que le cadre a de quoi défiler, pour qu'on sache qu'il y a une
//! suite (Damien : « il n'y a pas de barre de scroll, on ne la voit pas »). L'habit est celui du pouce de la page
//! (`--surface-4` en pilule, `--fill-strong` au survol), posé en surimpression à 3 points du bord droit.
use gpui::{Div, ScrollHandle, div, prelude::*, px};

use crate::theme;

/// Le pouce ne descend pas sous cette longueur (celle de Chromium).
const MIN_THUMB: f32 = 32.0;
const WIDTH: f32 = 6.0;
const INSET: f32 = 3.0;

/// La place et la longueur du pouce dans une piste de `view`, pour un défilement `top` sur `max`. PUR, testé.
pub fn thumb_geometry(view: f32, max: f32, top: f32) -> (f32, f32) {
    let length = (view * view / (view + max)).max(MIN_THUMB).min(view);
    let share = if max > 0.0 { (top / max).clamp(0.0, 1.0) } else { 0.0 };
    (share * (view - length), length)
}

/// Le pouce du cadre que `handle` suit, à poser DANS un parent `relative` qui a la taille du cadre ; `None` : rien
/// à défiler (ou le cadre pas encore mesuré).
pub fn scroll_thumb(handle: &ScrollHandle) -> Option<Div> {
    let view = f32::from(handle.bounds().size.height) - 2.0 * INSET;
    let max = f32::from(handle.max_offset().y);
    if max <= 0.5 || view <= MIN_THUMB {
        return None;
    }
    let (at, length) = thumb_geometry(view, max, -f32::from(handle.offset().y));
    let p = theme::palette();
    Some(
        div()
            .absolute()
            .right(px(INSET))
            .top(px(INSET + at))
            .w(px(WIDTH))
            .h(px(length))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_4),
    )
}

#[cfg(test)]
mod tests {
    use super::thumb_geometry;

    #[test]
    fn le_pouce_suit_le_defilement() {
        assert_eq!(thumb_geometry(800.0, 800.0, 0.0), (0.0, 400.0));
        assert_eq!(thumb_geometry(800.0, 800.0, 800.0), (400.0, 400.0));
        assert_eq!(thumb_geometry(800.0, 1_000_000.0, 0.0).1, 32.0);
        // Un défilement au-delà de la course (rebond) reste dans la piste.
        assert_eq!(thumb_geometry(800.0, 800.0, 900.0), (400.0, 400.0));
    }
}
