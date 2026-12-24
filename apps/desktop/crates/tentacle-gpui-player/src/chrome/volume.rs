//! Le VOLUME : le rond du son, qui s'étire en pilule vers la GAUCHE au survol et montre son curseur —
//! le bouton, lui, reste sous le pointeur. Le même trait que la barre de lecture, et sa poignée.
//! Replié, le curseur n'existe pas : rien n'est peint.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, Div, IntoElement, ParentElement, Pixels, Styled, canvas, div, px, relative};
use tentacle_gpui_kit::theme::{self, hex_alpha};

use super::tokens::{ROUND, fg, ink};

const WIDTH: f32 = 88.0;
/// La place que le curseur ouvert prend dans la pilule : 18 avant lui.
pub const SLOT: f32 = 18.0 + WIDTH;
const HEIGHT: f32 = 32.0;
const RAIL: f32 = 4.0;
const THUMB: f32 = 14.0;

/// Le volume (0 à 1) sous le pointeur : le centre de la poignée court d'un bout du rail à l'autre.
pub fn volume_at(x: Pixels, bounds: Bounds<Pixels>) -> f64 {
    let local = f32::from(x - bounds.origin.x);
    f64::from(((local - THUMB / 2.0) / (WIDTH - THUMB)).clamp(0.0, 1.0))
}

/// La pilule du volume : le `slider` à l'ouverture `open` (0 à 1), puis le bouton du son.
pub fn group(open: f32, slider: Option<impl IntoElement>, button: impl IntoElement) -> Div {
    div()
        .flex_none()
        .h(ROUND)
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .bg(ink())
        .children(slider.map(|slider| {
            // Il se découvre depuis le bouton : calé à droite, sa boîte s'ouvre.
            div()
                .relative()
                .flex_none()
                .w(px(SLOT * open))
                .h_full()
                .overflow_hidden()
                .opacity(open)
                .child(
                    div()
                        .absolute()
                        .right_0()
                        .top_0()
                        .bottom_0()
                        .flex()
                        .items_center()
                        .child(slider),
                )
        }))
        .child(button)
}

/// Le curseur ; son cadre est relevé dans `bounds` à chaque image. Les gestes se posent dessus.
pub fn slider(volume: f64, bounds: Rc<Cell<Bounds<Pixels>>>) -> Div {
    let volume = volume.clamp(0.0, 1.0) as f32;
    let bar = |share: f32, alpha: f32| {
        div()
            .absolute()
            .left_0()
            .top(px((HEIGHT - RAIL) / 2.0))
            .h(px(RAIL))
            .w(relative(share))
            .rounded(theme::RADIUS_PILL)
            .bg(hex_alpha(0xFFFFFF, alpha))
    };
    div()
        .relative()
        .flex_none()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .cursor_pointer()
        .child(
            canvas(move |frame, _, _| bounds.set(frame), |_, _, _, _| {})
                .absolute()
                .size_full(),
        )
        .child(bar(1.0, 0.26))
        .child(bar(volume, 1.0))
        .child(
            div()
                .absolute()
                .left(px(volume * (WIDTH - THUMB)))
                .top(px((HEIGHT - THUMB) / 2.0))
                .size(px(THUMB))
                .rounded(theme::RADIUS_PILL)
                .bg(fg())
                .shadow(theme::box_shadow(&[theme::ShadowLayer {
                    x: 0.0,
                    y: 1.0,
                    blur: 6.0,
                    spread: 0.0,
                    color: hex_alpha(0x000000, 0.45),
                    inset: false,
                }])),
        )
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::*;

    #[test]
    fn the_thumb_centre_maps_to_the_volume() {
        let bounds = Bounds::new(point(px(100.0), px(0.0)), size(px(WIDTH), px(HEIGHT)));
        assert_eq!(volume_at(px(100.0), bounds), 0.0);
        assert_eq!(volume_at(px(107.0), bounds), 0.0);
        assert!((volume_at(px(144.0), bounds) - 0.5).abs() < 1e-6);
        assert_eq!(volume_at(px(181.0), bounds), 1.0);
        assert_eq!(volume_at(px(400.0), bounds), 1.0);
    }
}
