//! L'AVANCEMENT en ruban : la barre de progression de la « Mue », aux couleurs de la maison. Du violet au rose puis à
//! l'or, par tranches comme un film ; ce qui est fait en plein, le reste en veilleuse, un trait où l'on en est.
use gpui::{IntoElement, Pixels, Rgba, div, prelude::*, px, relative};

use crate::theme;
use crate::theme::oklch::oklch;

const SLICES: usize = 56;

/// La couleur d'une tranche. PUR : le même ruban à chaque fois.
fn slice(at: usize) -> Rgba {
    let t = at as f32 / (SLICES - 1) as f32;
    // Un grain, comme d'un plan à l'autre : pas un dégradé lisse.
    let grain = ((at * 37 + 11) % 17) as f32 / 16.0 - 0.5;
    oklch(
        0.62 + 0.1 * t + 0.13 * grain,
        0.19 - 0.03 * grain.abs(),
        293.0 + 142.0 * t + 14.0 * grain,
        1.0,
    )
}

/// Le ruban à `done` (0 → 1), haut de `height`.
pub fn strip(done: f32, height: Pixels) -> impl IntoElement {
    let done = done.clamp(0.0, 1.0);
    let radius = (height / 2.0).min(px(5.0));
    let row = |opacity: f32| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .opacity(opacity)
            .children((0..SLICES).map(|at| div().h_full().flex_1().bg(slice(at))))
    };
    div()
        .relative()
        .w_full()
        .h(height)
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(radius)
                .overflow_hidden()
                .child(row(0.24)),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w(relative(done))
                .overflow_hidden()
                // Le ruban plein garde SA longueur : la part faite le découvre, elle ne l'étire pas.
                .children((done > 0.0).then(|| div().relative().h_full().w(relative(1.0 / done)).child(row(1.0)))),
        )
        .children((done > 0.0 && done < 1.0).then(|| {
            div()
                .absolute()
                .top(px(-3.0))
                .bottom(px(-3.0))
                .left(relative(done))
                .ml(px(-1.5))
                .w(px(3.0))
                .rounded(px(2.0))
                .bg(theme::palette().text_primary)
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::oklch::{lch, turn};

    #[test]
    fn it_goes_from_the_violet_to_the_gold_through_the_pink() {
        let hue = |at: usize| lch(slice(at)).hue;
        assert!(turn(hue(0), 293.0).abs() < 25.0);
        assert!(turn(hue(SLICES / 2), 4.0).abs() < 25.0);
        assert!(turn(hue(SLICES - 1), 75.0).abs() < 30.0);
    }
}
