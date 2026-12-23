//! L'ÉCHEC d'une lecture, en plein écran : la même affiche que l'attente, plus sombre (le message se lit
//! dessus). Le titre qu'on lançait en petit, puis QUOI en grand, POURQUOI, une aide, une à trois actions
//! — la principale en blanc —, les détails repliés avec « Copier ». L'icône est ambre si la cause peut
//! se réparer seule, rouge sinon. Le retour est à sa place.

use std::time::Duration;

use gpui::{
    Div, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful, StatefulInteractiveElement, Styled,
    Window, div, px, relative,
};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, icon, motion};

use super::buttons::pill;
use super::poster::{Backdrop, line, poster};
use super::problem_details::details;
use super::tokens::{INLINE, ROUND, WEIGHT_550, fg, fg_2, fg_3, head_top};

/// La largeur du message.
const WIDTH: f32 = 640.0;

/// Ce que l'écran dit, déjà traduit.
pub struct ProblemText {
    pub icon: Icon,
    /// La cause peut se réparer seule : l'icône est ambre.
    pub transient: bool,
    pub title: SharedString,
    pub reason: SharedString,
    pub hint: Option<SharedString>,
    pub details: Vec<SharedString>,
}

/// L'écran : le titre de la lecture, son image, le message, l'état des détails.
pub struct ProblemScreen {
    pub poster: Backdrop,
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
    /// Le retour, déjà habillé et posé.
    pub back: Div,
    /// Les actions, la principale d'abord, avec leur libellé.
    pub actions: Vec<(Stateful<Div>, SharedString)>,
    pub toggle: Stateful<Div>,
    pub copy: Stateful<Div>,
}

/// L'icône dans son disque.
fn badge(glyph: Icon, transient: bool) -> Div {
    let (fill, ink) = if transient {
        (hex_alpha(0xFBBF24, 0.18), hex(0xFCD34D))
    } else {
        (hex_alpha(0xEF4444, 0.2), hex(0xFCA5A5))
    };
    div()
        .flex_none()
        .size(px(48.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(fill)
        .child(icon(glyph, px(24.0), ink))
}

fn paragraph(text: SharedString, size: f32, leading: f32) -> Div {
    div()
        .max_w(px(WIDTH))
        .text_size(px(size))
        .line_height(px(leading))
        .child(text)
}

/// L'écran entier.
pub fn problem_screen(screen: ProblemScreen, gestures: ProblemGestures, window: &Window) -> impl IntoElement {
    let what = title(screen.text.title.clone(), TitleSize::D2)
        .max_width((window.viewport_size().width * 0.72).min(px(900.0)))
        .lines(3)
        .color(fg());
    let playing = [screen.title.clone(), screen.subtitle.clone()];
    let playing: Vec<_> = playing.into_iter().flatten().map(String::from).collect();
    let actions = gestures
        .actions
        .into_iter()
        .enumerate()
        .map(|(index, (button, label))| pill(button, label, index == 0));
    let words = div()
        .min_h(relative(1.0))
        .flex()
        .flex_col()
        .items_start()
        .justify_end()
        .px(INLINE)
        // Sous le retour, si le message est plus haut que la fenêtre.
        .pt(head_top(window) + ROUND + px(24.0))
        .pb(INLINE + px(6.0))
        .child(badge(screen.text.icon, screen.text.transient))
        .child(div().mt(px(18.0)).child(what))
        .children((!playing.is_empty()).then(|| line(playing.join(", ")).mt(px(10.0)).text_color(fg_3())))
        .child(
            paragraph(screen.text.reason.clone(), 17.0, 25.0)
                .mt(px(16.0))
                .font_weight(WEIGHT_550)
                .text_color(fg()),
        )
        .children(
            screen
                .text
                .hint
                .clone()
                .map(|hint| paragraph(hint, 15.0, 22.0).mt(px(6.0)).text_color(fg_2())),
        )
        .child(div().mt(px(22.0)).flex().flex_wrap().gap(px(8.0)).children(actions))
        .children(details(&screen, gestures.toggle, gestures.copy));
    let body = div()
        .id("player-problem-body")
        .absolute()
        .inset_0()
        .overflow_y_scroll()
        .child(words);
    let root = poster("player-problem-poster", screen.poster, window.viewport_size(), 0.62)
        .occlude()
        .child(body)
        .child(gestures.back);
    motion::fade_in("player-problem", root, Duration::from_millis(200))
}
