//! La LIGNE des réglages (`.ln` de la maquette) : un titre (15 / 600), une phrase (14, tertiaire), un
//! contrôle à droite, un filet au-dessus. Tout ce qui se règle, réglage du catalogue ou détail d'un
//! réglage, se dit par elle.
use gpui::{AnyElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_gpui_kit::theme;

/// La largeur de lecture d'une phrase.
const PHRASE: f32 = 560.0;

/// Le titre d'une ligne.
pub(super) fn line_title(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .text_size(px(15.0))
        .line_height(px(22.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(theme::palette().text_primary)
        .child(text.into())
}

/// La phrase d'une ligne.
pub(super) fn line_hint(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .max_w(px(PHRASE))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_tertiary)
        .child(text.into())
}

/// Une ligne : `head` (titre et phrase) et son contrôle, qui passe dessous quand la place manque.
pub(super) fn line_with(head: impl IntoElement, trailing: Option<AnyElement>) -> gpui::Div {
    div()
        .py(px(14.0))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(16.0))
        .gap_y(px(10.0))
        .child(div().flex_1().min_w(px(230.0)).child(head))
        .children(trailing.map(|control| div().flex_none().max_w_full().child(control)))
}

pub(super) fn line(
    title: impl Into<SharedString>,
    hint: Option<SharedString>,
    trailing: Option<AnyElement>,
) -> gpui::Div {
    let hint = hint.filter(|text| !text.is_empty()).map(line_hint);
    line_with(div().child(line_title(title)).children(hint), trailing)
}

/// Des lignes à la suite, un filet entre deux.
pub(super) fn lines(rows: impl IntoIterator<Item = AnyElement>) -> gpui::Div {
    let edge = theme::palette().border_subtle;
    div().children(rows.into_iter().enumerate().map(|(index, row)| {
        div()
            .when(index > 0, |row| row.border_t_1().border_color(edge))
            .child(row)
    }))
}

/// Le détail d'un réglage, sous sa ligne : un voile, coins de 14.
pub(super) fn inset() -> gpui::Div {
    div()
        .mb(px(14.0))
        .rounded(px(14.0))
        .bg(theme::palette().fill_subtle)
        .px(px(16.0))
        .py(px(2.0))
}
