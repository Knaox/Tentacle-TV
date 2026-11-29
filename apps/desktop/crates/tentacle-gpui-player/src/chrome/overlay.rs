//! Ce que la COQUILLE DE LECTURE montre (`PlaybackOverlay.tsx`) : la pilule d'un passage
//! (`overlayPill.tsx` — « Passer l'intro dans 3 s », sa jauge de décompte, la croix) et la PLACE de
//! la carte de l'épisode suivant (son dessin est au kit, `playback::up_next_card`, que Réglages ›
//! Lecture montre aussi en aperçu).
//!
//! Sous la référence au verre allumé la pilule est en verre NATIF ; ici son habit sans verre :
//! l'ivoire (#F4F2EE) et l'encre (#131315) de la même feuille, en dur dans les deux thèmes (posée
//! sur la vidéo).

use gpui::{
    Div, InteractiveElement, ParentElement, SharedString, Stateful, StatefulInteractiveElement, Styled, div, px,
};
use tentacle_gpui_kit::playback::{INK, IVORY, countdown_fill};
use tentacle_gpui_kit::theme::{self, ShadowLayer, WEIGHT_BOLD, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, components, icon, t};

use super::tokens::{INLINE, tabular_nums};

/// La pilule : `bottom: 40px`, remontée de 64 px quand les commandes sont là.
pub const PILL_BOTTOM: f32 = 40.0;
pub const PILL_LIFT: f32 = 64.0;
/// La carte : `sm:bottom-6 sm:right-6`, remontée de 80 px quand les commandes sont là.
pub const CARD_BOTTOM: f32 = 24.0;
pub const CARD_LIFT: f32 = 80.0;

/// La pilule d'un passage ou de la suite : l'action (`min-h-11 px-6 text-sm font-bold`), sa jauge,
/// puis — si elle se masque — un filet et la croix (44 px). Les gestes se posent sur ce qu'elle rend.
pub fn pill(
    label: impl Into<SharedString>,
    elapsed: Option<f32>,
    action: Stateful<Div>,
    close: Option<Stateful<Div>>,
) -> Div {
    let action = action
        .relative()
        .min_h(px(44.0))
        .px(px(24.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .rounded_l(theme::RADIUS_PILL)
        .hover(|style| style.bg(hex_alpha(0x000000, 0.07)))
        .children(countdown_fill(elapsed))
        .child(
            div()
                .relative()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_BOLD)
                .font_features(tabular_nums())
                .text_color(hex(INK))
                .child(label.into()),
        )
        .children(bench::probe("player.skip"));
    let mut pill = div()
        .flex()
        .items_stretch()
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(hex(IVORY))
        // `ring-1 ring-black/15`.
        .shadow(theme::box_shadow(&[ShadowLayer {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 1.0,
            color: hex_alpha(0x000000, 0.15),
            inset: false,
        }]))
        .occlude()
        .child(action);
    if let Some(close) = close {
        pill = pill
            // `my-3 w-px bg-black/10`.
            .child(div().flex_none().w(px(1.0)).my(px(12.0)).bg(hex_alpha(0x000000, 0.1)))
            .child(
                close
                    .relative()
                    .flex_none()
                    .size(px(44.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(icon(Icon::X, px(16.0), hex_alpha(0x000000, 0.55)))
                    .children(bench::probe("player.skip-dismiss"))
                    .tooltip(components::tip(t!("player:dismiss"))),
            );
    }
    pill
}

/// La place de la pilule : à droite, au pied ; remontée au-dessus des commandes quand elles sont là.
pub fn pill_slot(lift: f32) -> Div {
    div()
        .absolute()
        .right(INLINE)
        .bottom(px(PILL_BOTTOM + PILL_LIFT * lift))
}

/// La place de la carte : en bas à droite ; remontée au-dessus des commandes quand elles sont là.
pub fn card_slot(lift: f32) -> Div {
    div()
        .absolute()
        .right(px(24.0))
        .bottom(px(CARD_BOTTOM + CARD_LIFT * lift))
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
