//! Les pièces d'une affiche de mise à jour : le haut (numéro, mascotte, phrase), le ruban, les nouveautés, l'attente ;
//! et sa taille, qui se serre dans une fenêtre basse.
use gpui::{AnyElement, App, Div, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{ButtonSize, TitleSize, spinner, title};
use tentacle_gpui_kit::icons::mascot;
use tentacle_gpui_kit::notice::strip;
use tentacle_gpui_kit::theme;

/// Sous cette hauteur de fenêtre, l'affiche entière descendrait sur les boutons de l'accueil et des fiches.
const LOW_WINDOW: f32 = 760.0;

/// Les mesures de l'affiche.
#[derive(Clone, Copy)]
pub(super) struct Size {
    pub tight: bool,
    pub pad: f32,
    pub gap: f32,
    /// Le numéro : le plus grand texte de l'avis.
    pub number: f32,
    pub mascot: f32,
    /// Les nouveautés montrées : la référence ne montre que les quatre premières.
    pub lines: usize,
}

impl Size {
    pub(super) fn of(window: &Window) -> Self {
        let tight = window.viewport_size().height < px(LOW_WINDOW);
        if tight {
            return Self {
                tight,
                pad: 14.0,
                gap: 10.0,
                number: 54.0,
                mascot: 60.0,
                lines: 2,
            };
        }
        Self {
            tight,
            pad: 20.0,
            gap: 14.0,
            number: 92.0,
            mascot: 124.0,
            lines: 4,
        }
    }
}

/// Le numéro seul, sans son build : « 1.53.0+1538123 » s'affiche 1.53.0.
fn number(version: &str) -> &str {
    version.split('+').next().unwrap_or(version)
}

/// Le haut de l'affiche : le numéro, la mascotte qui regarde par-dessus, ce qui se passe, et une phrase.
pub(super) fn head(version: &str, said: String, body: String, size: Size, cx: &mut App) -> Div {
    let p = theme::palette();
    div()
        .relative()
        .child(
            div()
                .absolute()
                .top(px(if size.tight { -2.0 } else { -8.0 }))
                .right(px(if size.tight { 28.0 } else { 20.0 }))
                .child(mascot(px(size.mascot), cx)),
        )
        .child(
            title(SharedString::from(number(version).to_owned()), TitleSize::D1)
                .points(px(size.number))
                .max_width(px(250.0))
                .color(p.accent),
        )
        .child(
            div()
                .mt(px(if size.tight { 7.0 } else { 12.0 }))
                // En grand, la mascotte descend jusqu'ici : un titre long passe à la ligne avant elle.
                .when(!size.tight, |line| line.pr(px(116.0)))
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(if size.tight { 16.0 } else { 18.0 }))
                .line_height(px(if size.tight { 21.0 } else { 23.0 }))
                .font_weight(theme::WEIGHT_650)
                .child(said),
        )
        .child(paragraph(body).mt(px(4.0)))
}

pub(super) fn paragraph(text: String) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_secondary)
        .child(text)
}

/// Le ruban de l'avancement, et son compte.
pub(super) fn progress(done: f32) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(div().flex_1().child(strip(done, px(10.0))))
        .child(
            div()
                .min_w(px(38.0))
                .text_right()
                .text_size(px(14.0))
                .font_weight(theme::WEIGHT_650)
                .child(format!("{} %", (done * 100.0).round() as u32)),
        )
}

pub(super) fn news(lines: Vec<String>) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .max_h(px(132.0))
        .overflow_hidden()
        .children(lines.into_iter().map(|line| {
            div()
                .flex()
                .gap(px(10.0))
                .child(
                    div()
                        .mt(px(7.0))
                        .size(px(5.0))
                        .flex_none()
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.accent),
                )
                .child(paragraph(line).min_w_0())
        }))
}

/// L'installation est en route : un anneau tourne, il n'y a plus rien à presser.
pub(super) fn working(words: String, size: ButtonSize) -> AnyElement {
    let p = theme::palette();
    let (ring, text) = if size == ButtonSize::Large {
        (24.0, 17.0)
    } else {
        (18.0, 15.0)
    };
    div()
        .h(px(if size == ButtonSize::Large { 52.0 } else { 36.0 }))
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(spinner("app-update-working", px(ring), p.accent))
        .child(div().text_size(px(text)).font_weight(theme::WEIGHT_650).child(words))
        .into_any_element()
}
