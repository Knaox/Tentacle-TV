//! Les briques de la « Mue » dans l'administration : le PANNEAU (`.pan`), la LIGNE (`.ln` : une image à
//! gauche, un titre, une phrase, ce qui se fait à droite), le CHIFFRE à l'affiche (`.big`), les colonnes
//! égales (`.two`, `.three`, `.four`) et les visages qui se chevauchent. Les mêmes cotes que les réglages.
use gpui::{AnyElement, Div, ParentElement, Pixels, SharedString, Styled, div, prelude::*, px};
use tentacle_gpui_kit::components::{Title, TitleSize, panel, title};
use tentacle_gpui_kit::theme;

/// La marge d'un panneau, de côté.
pub const SIDE: Pixels = px(22.0);
/// L'écart entre deux panneaux.
pub const BETWEEN: Pixels = px(14.0);

/// Un panneau et sa marge.
pub fn pan() -> Div {
    panel().px(SIDE).py(px(20.0))
}

/// Le titre d'un panneau (`.h4` : 16 / 650), ce qui l'accompagne à droite.
pub fn pan_title(text: impl Into<SharedString>, trailing: Option<AnyElement>) -> Div {
    div()
        .mb(px(6.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(heading(text))
        .children(trailing.map(|trailing| div().flex_none().child(trailing)))
}

/// Le texte d'un titre de panneau, seul.
pub fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .min_w_0()
        .text_size(px(16.0))
        .line_height(px(22.0))
        .font_weight(theme::WEIGHT_650)
        .text_color(theme::palette().text_primary)
        .child(text.into())
}

/// Un panneau titré.
pub fn titled(text: impl Into<SharedString>) -> Div {
    pan().child(pan_title(text, None))
}

/// La phrase d'un panneau ou d'une ligne (`.s`).
pub fn hint(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_tertiary)
        .child(text.into())
}

/// Le titre d'une ligne (`.ln .t`).
pub fn name(text: impl Into<SharedString>) -> Div {
    div()
        .min_w_0()
        .text_size(px(15.0))
        .line_height(px(22.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(theme::palette().text_primary)
        .child(text.into())
}

/// Une ligne : `lead` à gauche, `body` au milieu, `trailing` à droite, qui passe dessous s'il ne tient pas.
pub fn line_with(lead: Option<AnyElement>, body: impl IntoElement, trailing: Option<AnyElement>) -> Div {
    div()
        .py(px(14.0))
        .flex()
        .items_center()
        .gap(px(16.0))
        .children(lead.map(|lead| div().flex_none().child(lead)))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_x(px(16.0))
                .gap_y(px(10.0))
                .child(div().flex_1().min_w(px(200.0)).child(body))
                .children(trailing.map(|trailing| div().flex_none().max_w_full().child(trailing))),
        )
}

/// Une ligne à titre et phrase.
pub fn line(
    lead: Option<AnyElement>,
    title: impl Into<SharedString>,
    phrase: Option<SharedString>,
    trailing: Option<AnyElement>,
) -> Div {
    let phrase = phrase.filter(|text| !text.is_empty()).map(hint);
    line_with(lead, div().child(name(title)).children(phrase), trailing)
}

/// Des lignes à la suite, un filet entre deux.
pub fn lines(rows: impl IntoIterator<Item = AnyElement>) -> Div {
    let edge = theme::palette().border_subtle;
    div().children(rows.into_iter().enumerate().map(|(index, row)| {
        div()
            .when(index > 0, |row| row.border_t_1().border_color(edge))
            .child(row)
    }))
}

/// Ce qui se range à droite d'une ligne, à la suite.
pub fn aside() -> Div {
    div().flex().flex_wrap().items_center().justify_end().gap(px(8.0))
}

/// Un chiffre à l'affiche (`.big` : 44 ; les tuiles de l'accueil : 58).
pub fn big(text: impl Into<SharedString>, points: f32) -> Title {
    title(text, TitleSize::D2)
        .points(px(points))
        .color(theme::palette().text_primary)
}

/// Des colonnes égales, à 14 d'écart.
pub fn columns(count: u16) -> Div {
    div().grid().grid_cols(count).gap(BETWEEN)
}

/// Des visages qui se chevauchent : chacun mord sur le précédent, un liseré de la couleur du panneau entre.
pub fn stacked_faces(faces: impl IntoIterator<Item = Div>) -> Div {
    let ground = theme::palette().surface_1;
    div()
        .flex()
        .flex_none()
        .children(faces.into_iter().enumerate().map(|(index, face)| {
            div()
                .when(index > 0, |face| face.ml(px(-11.0)))
                .rounded_full()
                .border_2()
                .border_color(ground)
                .child(face)
        }))
}
