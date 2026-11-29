//! L'ENCART « Vous regardez encore ? » (`StillWatchingPrompt.tsx`, habit `legacy`) : une carte
//! sombre presque opaque (#131315, 340 px, rayon 20, `p-5`), l'icône dans son puits (sablier ou
//! pause), le titre (Bricolage 16 / 600) et sa phrase (14 px, blanc 0,75) ; pendant la question,
//! la barre du décompte (4 px, dégradé de jauge) qui se vide ; les boutons en pilule, 44 px —
//! « Continuer » ivoire, « Mettre en pause » blanc 0,12 ; après la pause, « Reprendre ».
//! Il entre en fondu et montée de 8 px (200 ms). Il se pose à la place de la pilule de passage.
//!
//! Sous la référence au verre allumé l'encart est un verre (`lgp-card`) : pas porté — comme la
//! pilule et la carte « À suivre », l'habit sans verre.

use gpui::{
    App, Div, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, relative,
};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, motion, t};

use super::tokens::progress_fill;
use crate::session::still_watching::StillWatchingShown;

/// L'encre de la carte (`bg-[#131315]`).
const INK: u32 = 0x131315;
const IVORY: u32 = 0xF4F2EE;

/// Secondes affichées : arrondies au-dessus, jamais « 0 seconde » tant que la question est posée.
pub fn countdown_seconds(remaining_ms: f64) -> f64 {
    (remaining_ms / 1000.0).ceil().max(1.0)
}

/// Un bouton de l'encart : la pilule, son voile de survol (150 ms) ; le geste se pose sur ce
/// qu'il rend (il arrête la propagation : un clic ne vaut pas « présence » par-dessous).
pub fn button(
    id: &'static str,
    label: SharedString,
    primary: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let (bg, ink, veil) = if primary {
        (hex(IVORY), hex(INK), hex_alpha(0x000000, 0.07))
    } else {
        (hex_alpha(0xFFFFFF, 0.12), hex(0xFFFFFF), hex_alpha(0xFFFFFF, 0.1))
    };
    let fade = std::time::Duration::from_millis(150);
    let (level, track) = motion::hover((id, 0usize), (fade, fade), theme::ease_css(), window, cx);
    div()
        .id(id)
        .relative()
        .flex_1()
        .min_h(px(44.0))
        .px(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .bg(bg)
        .text_color(ink)
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(if primary { WEIGHT_BOLD } else { WEIGHT_SEMIBOLD })
        .on_hover(track)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(div().absolute().inset_0().bg(veil).opacity(level))
        .child(div().relative().child(label))
        .children(bench::probe(format!("player.still.{id}")))
}

/// La barre du décompte : la part qui reste, en dégradé de jauge.
fn countdown_bar(fraction: f32) -> Div {
    let (from, to) = progress_fill();
    div()
        .mt(px(16.0))
        .h(px(4.0))
        .w_full()
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0xFFFFFF, 0.14))
        .child(
            div()
                .h_full()
                .w(relative(fraction.clamp(0.0, 1.0)))
                .rounded(theme::RADIUS_PILL)
                .bg(linear_gradient(
                    90.0,
                    linear_color_stop(from, 0.0),
                    linear_color_stop(to, 1.0),
                )),
        )
}

/// La carte ; `buttons` : ceux de la phase (« Continuer », « Mettre en pause » ; ou « Reprendre »).
pub fn card(shown: StillWatchingShown, buttons: Vec<Stateful<Div>>) -> impl IntoElement {
    let asking = matches!(shown, StillWatchingShown::Asking { .. });
    let (title, body, glyph) = match shown {
        StillWatchingShown::Asking { remaining_ms, .. } => (
            t!("player:stillWatching.title"),
            t!(
                "player:stillWatching.countdown",
                count = countdown_seconds(remaining_ms)
            ),
            Icon::Hourglass,
        ),
        StillWatchingShown::Paused => (
            t!("player:stillWatching.pausedTitle"),
            t!("player:stillWatching.pausedBody"),
            Icon::Pause,
        ),
    };
    let shadow: Hsla = hex_alpha(0x000000, 0.5).into();
    let ring: Rgba = hex_alpha(0x000000, 0.2);
    let mut card = div()
        .id("player-still-watching")
        .w(px(340.0))
        .overflow_hidden()
        .rounded(px(20.0))
        .bg(hex(INK))
        .border_1()
        .border_color(ring)
        .shadow(vec![gpui::BoxShadow {
            color: shadow,
            offset: gpui::point(px(0.0), px(12.0)),
            blur_radius: px(40.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .p(px(20.0))
        .text_color(hex(0xFFFFFF))
        // Un clic sur l'encart ne traverse pas : ni pause par-dessous, ni « présence ».
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_none()
                        .size(px(40.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .bg(hex_alpha(0xFFFFFF, 0.1))
                        .child(icon(glyph, px(18.0), hex(0xFFFFFF))),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .font_family(theme::FONT_DISPLAY)
                                .text_size(px(16.0))
                                .line_height(px(22.0))
                                .font_weight(WEIGHT_SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            div()
                                .mt(px(4.0))
                                .text_size(px(14.0))
                                .line_height(px(22.75))
                                .text_color(hex_alpha(0xFFFFFF, 0.75))
                                .child(body),
                        ),
                ),
        );
    if let StillWatchingShown::Asking {
        remaining_ms,
        countdown_ms,
    } = shown
    {
        let fraction = if countdown_ms > 0.0 {
            (remaining_ms / countdown_ms) as f32
        } else {
            0.0
        };
        card = card.child(countdown_bar(fraction));
    }
    let row = div()
        .flex()
        .gap(px(8.0))
        .mt(px(if asking { 16.0 } else { 20.0 }))
        .children(buttons);
    motion::rise_in(
        "player-still-watching-in",
        card.child(row).children(bench::probe("player.still")),
        std::time::Duration::from_millis(200),
        8.0,
    )
}

#[cfg(test)]
mod tests {
    use super::countdown_seconds;

    #[test]
    fn the_countdown_never_says_zero_seconds() {
        assert_eq!(countdown_seconds(9_200.0), 10.0);
        assert_eq!(countdown_seconds(1_000.0), 1.0);
        assert_eq!(countdown_seconds(0.0), 1.0);
    }
}
