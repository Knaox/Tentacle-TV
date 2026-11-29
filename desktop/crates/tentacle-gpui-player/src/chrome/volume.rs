//! Le CURSEUR DU VOLUME (`.lgp-range`) : 84 × 24, à 8 px du bord gauche de la capsule et 2 px du
//! bouton ; un rail de 4 px rempli au dégradé de marque jusqu'au volume, une poignée blanche de
//! 12 px. Il n'existe que déplié (au survol du groupe) : rien n'est peint sinon.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, Div, ParentElement, Pixels, Styled, canvas, div, linear_color_stop, linear_gradient, px, relative};
use tentacle_gpui_kit::theme::{self, ShadowLayer, hex_alpha};

use super::tokens::{fg, progress_fill, track};

const WIDTH: f32 = 84.0;
/// La place que le curseur déplié prend dans la capsule : 8 px, le curseur, 2 px.
pub const SLOT: f32 = 8.0 + WIDTH + 2.0;
const HEIGHT: f32 = 24.0;
const RAIL: f32 = 4.0;
const THUMB: f32 = 12.0;

/// Le volume (0 à 1) sous le pointeur : le centre de la poignée court de 6 px à 78 px.
pub fn volume_at(x: Pixels, bounds: Bounds<Pixels>) -> f64 {
    let local = f32::from(x - bounds.origin.x);
    f64::from(((local - THUMB / 2.0) / (WIDTH - THUMB)).clamp(0.0, 1.0))
}

/// Le curseur ; son cadre est relevé dans `bounds` à chaque image. Les gestes se posent dessus.
pub fn slider(volume: f64, bounds: Rc<Cell<Bounds<Pixels>>>) -> Div {
    let volume = volume.clamp(0.0, 1.0) as f32;
    let (from, to) = progress_fill();
    let edge = |y: f32, blur: f32, spread: f32, alpha: f32| ShadowLayer {
        x: 0.0,
        y,
        blur,
        spread,
        color: hex_alpha(0x000000, alpha),
        inset: false,
    };
    div()
        .relative()
        .flex_none()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .ml(px(8.0))
        .mr(px(2.0))
        .cursor_pointer()
        .child(
            canvas(move |frame, _, _| bounds.set(frame), |_, _, _, _| {})
                .absolute()
                .size_full(),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px((HEIGHT - RAIL) / 2.0))
                .h(px(RAIL))
                .rounded(theme::RADIUS_PILL)
                .overflow_hidden()
                .bg(track())
                // `--lg-player-progress-edge`.
                .shadow(theme::box_shadow(&[
                    edge(0.0, 0.0, 0.5, 0.45),
                    edge(1.0, 3.0, 0.0, 0.4),
                ]))
                .child(div().h_full().w(relative(volume)).bg(linear_gradient(
                    90.0,
                    linear_color_stop(from, 0.0),
                    linear_color_stop(to, 1.0),
                ))),
        )
        .child(
            div()
                .absolute()
                .left(px(volume * (WIDTH - THUMB)))
                .top(px((HEIGHT - THUMB) / 2.0))
                .size(px(THUMB))
                .rounded(theme::RADIUS_PILL)
                .bg(fg())
                // `--lg-player-thumb-edge`.
                .shadow(theme::box_shadow(&[edge(0.0, 0.0, 0.5, 0.35)])),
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
        assert_eq!(volume_at(px(106.0), bounds), 0.0);
        assert!((volume_at(px(142.0), bounds) - 0.5).abs() < 1e-6);
        assert_eq!(volume_at(px(178.0), bounds), 1.0);
        assert_eq!(volume_at(px(400.0), bounds), 1.0);
    }
}
