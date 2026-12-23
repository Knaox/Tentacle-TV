//! Ce que la COQUILLE DE LECTURE pose sur la vidéo : la pilule d'un passage (« Passer l'intro dans
//! 3 s », sa jauge de décompte, la croix) et la PLACE de la carte de l'épisode suivant (son dessin est
//! au kit, `playback::up_next_card`, que Réglages › Lecture montre aussi en aperçu).
//!
//! Blanche, parce que c'est le geste qu'on attend à cet instant ; au-dessus du pied quand les
//! commandes sont là, au bord sinon.

use gpui::{
    Div, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful, StatefulInteractiveElement, Styled,
    div, px,
};
use tentacle_gpui_kit::playback::countdown_fill;
use tentacle_gpui_kit::theme::{self, WEIGHT_650, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::tip::tip;
use super::tokens::{FLOAT_BOTTOM, INLINE, fg, on_white, tabular_nums, white_hover};

/// La pilule : l'action et son icône, sa jauge, puis — si elle se masque — un filet et la croix. Les
/// gestes se posent sur ce qu'elle rend.
pub fn pill(
    label: impl Into<SharedString>,
    elapsed: Option<f32>,
    action: Stateful<Div>,
    close: Option<Stateful<Div>>,
) -> Div {
    let glyph = |which: Icon, size: f32| icon(which, px(size), on_white()).relative();
    let action = action
        .relative()
        .h(px(44.0))
        .pl(px(20.0))
        .pr(px(if close.is_some() { 16.0 } else { 20.0 }))
        .flex()
        .items_center()
        .gap(px(9.0))
        .cursor_pointer()
        .rounded_l(theme::RADIUS_PILL)
        .hover(|style| style.bg(white_hover()))
        .children(countdown_fill(elapsed))
        .child(
            div()
                .relative()
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_650)
                .font_features(tabular_nums())
                .text_color(on_white())
                .child(label.into()),
        )
        .child(glyph(Icon::SkipForwardFill, 18.0))
        .children(bench::probe("player.skip"));
    let action = if close.is_some() {
        action
    } else {
        action.rounded(theme::RADIUS_PILL)
    };
    div()
        .flex()
        .items_stretch()
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(fg())
        .occlude()
        .child(action)
        .children(close.is_some().then(|| {
            div()
                .flex_none()
                .w(px(1.0))
                .my(px(12.0))
                .bg(hex_alpha(0x000000, 0.14))
                .into_any_element()
        }))
        .children(close.map(|close| {
            close
                .relative()
                .flex_none()
                .size(px(44.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .rounded_r(theme::RADIUS_PILL)
                .hover(|style| style.bg(white_hover()))
                .child(icon(Icon::X, px(16.0), hex_alpha(0x000000, 0.62)))
                .children(bench::probe("player.skip-dismiss"))
                .tooltip(tip(t!("player:dismiss")))
        }))
}

/// Ce qui flotte à droite : au-dessus du pied (`lift` 1), au bord quand les commandes sont parties (0).
pub fn float_slot(lift: f32) -> Div {
    let edge = f32::from(INLINE);
    div()
        .absolute()
        .right(INLINE)
        .bottom(px(edge + (FLOAT_BOTTOM - edge) * lift))
}

/// Le temps écoulé d'un décompte, de 0 à 1 : il reste `seconds` sur `total_ms`.
pub fn countdown_elapsed(seconds: f64, total_ms: f64) -> Option<f32> {
    (total_ms > 0.0).then(|| (1.0 - seconds * 1000.0 / total_ms).clamp(0.0, 1.0) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_countdown_fills_from_the_left() {
        assert_eq!(countdown_elapsed(5.0, 5000.0), Some(0.0));
        assert_eq!(countdown_elapsed(2.5, 5000.0), Some(0.5));
        assert_eq!(countdown_elapsed(0.0, 5000.0), Some(1.0));
        assert_eq!(countdown_elapsed(3.0, 0.0), None);
    }
}
