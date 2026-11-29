//! L'ÉCHEC d'une lecture, en plein écran (`PlaybackProblemScreen.tsx`, `ProblemPanel.tsx`,
//! `ProblemDetails.tsx`) : l'image du titre assombrie (plus que l'attente : le message se lit
//! dessus), son titre et l'épisode, puis le message en bas à gauche — l'icône dans sa pastille (ambre
//! si la cause peut se réparer seule, rouge sinon), QUOI, POURQUOI, une aide, une à trois actions (la
//! principale en blanc), les détails repliés avec « Copier » ; « Retour » en haut à gauche. Le
//! lecteur reste sombre quel que soit le thème (couleurs en dur).
//! Écart : `tracking-tight` (−0,025 em) n'existe pas dans GPUI.

use std::time::Duration;

use gpui::{
    Background, Div, InteractiveElement, IntoElement, ParentElement, Pixels, Rgba, SharedString, Size, Stateful,
    StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, px, relative,
};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, motion};

use super::problem_details::details;

/// Ce que l'écran dit, déjà traduit.
pub struct ProblemText {
    pub icon: Icon,
    /// La cause peut se réparer seule : la pastille est ambre.
    pub transient: bool,
    pub title: SharedString,
    pub reason: SharedString,
    pub hint: Option<SharedString>,
    pub details: Vec<SharedString>,
}

/// L'écran : le titre de la lecture, son image, le message, l'état des détails.
pub struct ProblemScreen {
    pub poster: Option<String>,
    pub title: Option<SharedString>,
    pub subtitle: Option<SharedString>,
    pub text: ProblemText,
    pub details_open: bool,
    /// « Copié » : le texte est dans le presse-papiers (2 s).
    pub copied: bool,
    /// Les libellés de « Détails » / « Masquer les détails » et de « Copier » / « Copié ».
    pub details_label: SharedString,
    pub copy_label: SharedString,
}

/// Les gestes, déjà câblés (`id` et `on_click`) : l'écran ne fait que les habiller.
pub struct ProblemGestures {
    pub back: Stateful<Div>,
    pub back_label: SharedString,
    /// Les actions, la principale d'abord, avec leur libellé.
    pub actions: Vec<(Stateful<Div>, SharedString)>,
    pub toggle: Stateful<Div>,
    pub copy: Stateful<Div>,
}

/// `bg-gradient-to-t from-black via-black/85 to-black/55`, en deux bandes.
fn veil() -> Div {
    let band = |share: f32, top: Rgba, bottom: Rgba| {
        let fill: Background = linear_gradient(180.0, linear_color_stop(top, 0.0), linear_color_stop(bottom, 1.0));
        div().w_full().h(relative(share)).bg(fill)
    };
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .child(band(0.5, hex_alpha(0x000000, 0.55), hex_alpha(0x000000, 0.85)))
        .child(band(0.5, hex_alpha(0x000000, 0.85), hex(0x000000)))
}

fn back_button(back: Stateful<Div>, label: SharedString) -> impl IntoElement {
    back.absolute()
        .left(px(32.0))
        .top(px(32.0))
        .min_h(px(44.0))
        .px(px(20.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .border_1()
        .border_color(hex_alpha(0xFFFFFF, 0.2))
        .bg(hex_alpha(0x000000, 0.45))
        .hover(|style| style.bg(hex_alpha(0x000000, 0.7)))
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(hex(0xFFFFFF))
        .child(icon(Icon::CaretLeftBold, px(20.0), hex(0xFFFFFF)))
        .child(label)
        .children(bench::probe("player.problem-back"))
}

/// Une action : la principale en blanc, les autres en verre sombre bordé.
fn action(button: Stateful<Div>, label: SharedString, primary: bool) -> impl IntoElement {
    let button = button
        .min_h(px(44.0))
        .px(px(20.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .text_size(px(15.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD);
    let button = if primary {
        button
            .bg(hex(0xFFFFFF))
            .text_color(hex(0x000000))
            .hover(|style| style.bg(hex_alpha(0xFFFFFF, 0.85)))
    } else {
        button
            .border_1()
            .border_color(hex_alpha(0xFFFFFF, 0.3))
            .bg(hex_alpha(0x000000, 0.35))
            .text_color(hex_alpha(0xFFFFFF, 0.9))
            .hover(|style| style.bg(hex_alpha(0xFFFFFF, 0.1)))
    };
    button.child(label)
}

/// L'écran entier ; `size` : celle de la scène (l'image du titre la couvre).
pub fn problem_screen(screen: ProblemScreen, gestures: ProblemGestures, size: Size<Pixels>) -> impl IntoElement {
    let mut root = div().absolute().inset_0().overflow_hidden().occlude().bg(hex(0x0A0A12));
    if screen.poster.is_some() {
        root = root.child(
            div().absolute().inset_0().child(
                ImageBox::new("player-problem-poster", screen.poster.clone())
                    .display_size(size)
                    .placeholder(Placeholder::None)
                    .eager(),
            ),
        );
    }
    let (chip_fill, chip_ink) = if screen.text.transient {
        (hex_alpha(0xFBBF24, 0.15), hex(0xFCD34D))
    } else {
        (hex_alpha(0xEF4444, 0.15), hex(0xFCA5A5))
    };
    let mut alert = div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .child(
            div()
                .mb(px(2.0))
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(chip_fill)
                .child(icon(screen.text.icon, px(20.0), chip_ink)),
        )
        .child(
            div()
                .text_size(px(24.0))
                .line_height(px(32.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(hex(0xFFFFFF))
                .child(screen.text.title.clone()),
        )
        .child(
            div()
                .text_size(px(16.0))
                .line_height(px(26.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(hex_alpha(0xFFFFFF, 0.9))
                .child(screen.text.reason.clone()),
        );
    if let Some(hint) = screen.text.hint.clone() {
        alert = alert.child(
            div()
                .text_size(px(14.0))
                .line_height(px(23.0))
                .text_color(hex_alpha(0xFFFFFF, 0.65))
                .child(hint),
        );
    }
    let actions = gestures
        .actions
        .into_iter()
        .enumerate()
        .map(|(index, (button, label))| action(button, label, index == 0));
    let panel = div()
        .w_full()
        .max_w(px(576.0))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(16.0))
        .child(alert)
        .child(div().mt(px(4.0)).flex().flex_wrap().gap(px(8.0)).children(actions))
        .children(details(&screen, gestures.toggle, gestures.copy));
    let mut heading = div().max_w(px(768.0));
    if let Some(title) = screen.title.clone() {
        heading = heading.child(
            div()
                .truncate()
                .text_size(px(30.0))
                .line_height(px(36.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(hex(0xFFFFFF))
                .child(title),
        );
    }
    if let Some(subtitle) = screen.subtitle.clone() {
        heading = heading.child(
            div()
                .mt(px(4.0))
                .truncate()
                .text_size(px(16.0))
                .line_height(px(24.0))
                .text_color(hex_alpha(0xFFFFFF, 0.55))
                .child(subtitle),
        );
    }
    let body = div()
        .id("player-problem-body")
        .absolute()
        .inset_0()
        .overflow_y_scroll()
        .child(
            div()
                .min_h(relative(1.0))
                .flex()
                .flex_col()
                .justify_end()
                .gap(px(20.0))
                .px(px(64.0))
                .pt(px(96.0))
                .pb(px(64.0))
                .child(heading)
                .child(panel),
        );
    let root = root
        .child(veil())
        .child(body)
        .child(back_button(gestures.back, gestures.back_label));
    motion::fade_in("player-problem", root, Duration::from_millis(200))
}
