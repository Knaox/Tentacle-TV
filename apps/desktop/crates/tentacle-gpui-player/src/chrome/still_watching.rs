//! L'ENCART « Vous regardez encore ? » : la surface d'un panneau du lecteur, posée à la place de la
//! pilule de passage. Le titre en lettres étroites, sa phrase ; pendant la question, le décompte en
//! filet blanc qui se vide ; « Continuer » en blanc, « Mettre en pause » en gris ; après la pause,
//! « Reprendre ». Il entre en fondu et montée de 8 points.

use gpui::{
    Div, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div, px, relative,
};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, motion, t};

use super::buttons::pill;
use super::panel::surface;
use super::tokens::{PANEL_WIDTH, fg, fg_2, tabular_nums};

/// Ce que l'encart montre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown {
    /// La question : le temps qui reste, la durée du décompte (millisecondes).
    Asking { remaining_ms: f64, countdown_ms: f64 },
    /// Sans réponse : « Lecture en pause ».
    Paused,
}

/// Secondes affichées : arrondies au-dessus, jamais « 0 seconde » tant que la question est posée.
pub fn countdown_seconds(remaining_ms: f64) -> f64 {
    (remaining_ms / 1000.0).ceil().max(1.0)
}

/// Un bouton de l'encart ; le geste se pose sur ce qu'il rend (il arrête la propagation : un clic ne
/// vaut pas « présence » par-dessous).
pub fn button(id: &'static str, label: SharedString, primary: bool) -> Stateful<Div> {
    pill(div().id(id), label, primary)
        .flex_1()
        .px(px(14.0))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(bench::probe(format!("player.still.{id}")))
}

/// Le décompte : la part qui reste.
fn countdown_bar(fraction: f32) -> Div {
    div()
        .mt(px(16.0))
        .h(px(4.0))
        .w_full()
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0xFFFFFF, 0.18))
        .child(
            div()
                .h_full()
                .w(relative(fraction.clamp(0.0, 1.0)))
                .rounded(theme::RADIUS_PILL)
                .bg(fg()),
        )
}

/// La carte ; `buttons` : ceux de la phase (« Continuer », « Mettre en pause » ; ou « Reprendre »).
pub fn card(shown: Shown, buttons: Vec<Stateful<Div>>) -> impl IntoElement {
    let (heading, body, glyph) = match shown {
        Shown::Asking { remaining_ms, .. } => (
            t!("player:stillWatching.title"),
            t!(
                "player:stillWatching.countdown",
                count = countdown_seconds(remaining_ms)
            ),
            Icon::Hourglass,
        ),
        Shown::Paused => (
            t!("player:stillWatching.pausedTitle"),
            t!("player:stillWatching.pausedBody"),
            Icon::Pause,
        ),
    };
    let words = div()
        .min_w_0()
        .flex_1()
        .child(title(heading, TitleSize::D3).max_width(px(262.0)).lines(2))
        .child(
            div()
                .mt(px(6.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_features(tabular_nums())
                .text_color(fg_2())
                .child(body),
        );
    let bar = match shown {
        Shown::Asking {
            remaining_ms,
            countdown_ms,
        } => Some(countdown_bar(if countdown_ms > 0.0 {
            (remaining_ms / countdown_ms) as f32
        } else {
            0.0
        })),
        Shown::Paused => None,
    };
    let card = surface("player-still-watching")
        .w(PANEL_WIDTH)
        .p(px(20.0))
        // Un clic sur l'encart ne traverse pas : ni pause par-dessous, ni « présence ».
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(14.0))
                .child(div().flex_none().pt(px(3.0)).child(icon(glyph, px(24.0), fg())))
                .child(words),
        )
        .children(bar)
        .child(div().flex().gap(px(8.0)).mt(px(18.0)).children(buttons))
        .children(bench::probe("player.still"));
    motion::rise_in(
        "player-still-watching-in",
        div().child(card),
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
