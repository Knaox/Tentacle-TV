//! Les lignes des droits (`RightRows.tsx`, `ChoiceRight.tsx`, `fieldStyles.ts`) : le libellé et son
//! aide, l'interrupteur, la liste à cocher par NOM, le choix à quelques valeurs expliquées, la note
//! d'information, et le refus du serveur dit sous le réglage.
use gpui::{
    AnyElement, App, ClickEvent, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use tentacle_gpui_kit::components::CheckRow;
use tentacle_gpui_kit::{Icon, bench, icon, theme};

use crate::switch::switch;

/// `FIELD_LABEL` puis `FIELD_HINT` : 14 / 500, puis 12 à l'interligne détendu, encre tertiaire.
pub(super) fn labelled(label: String, hint: String) -> Div {
    let p = theme::palette();
    div()
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_primary)
                .child(label),
        )
        .child(
            div()
                .mt(px(2.0))
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(p.text_tertiary)
                .child(hint),
        )
}

/// `RightError` : le refus du serveur sous le réglage qui l'a provoqué.
pub(super) fn right_error(text: Option<String>) -> Option<Div> {
    text.map(|said| {
        div()
            .mt(px(6.0))
            .text_size(px(13.0))
            .line_height(px(19.0))
            .text_color(theme::palette().status_error_fg)
            .child(said)
    })
}

/// `ToggleRight` : libellé, une ligne d'explication, l'interrupteur à droite ; le refus dessous.
pub(super) fn toggle_row(
    id: impl Into<SharedString>,
    label: String,
    hint: String,
    on: bool,
    disabled: bool,
    error: Option<String>,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let id: SharedString = id.into();
    div()
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.0))
                .child(labelled(label, hint).min_w_0().flex_1())
                .child(
                    div()
                        .pt(px(2.0))
                        .flex_none()
                        .relative()
                        .child(switch(
                            gpui::ElementId::Name(id.clone()),
                            on,
                            disabled,
                            false,
                            on_toggle,
                        ))
                        .children(bench::probe(id)),
                ),
        )
        .children(right_error(error))
}

/// Une ligne à cocher (`CheckList` › `label`) : 40 de haut, le nom, un détail discret au bout.
pub(super) fn check_row(
    id: impl Into<SharedString>,
    name: String,
    detail: Option<String>,
    on: bool,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id: SharedString = id.into();
    CheckRow::new(id, name, on)
        .detail(detail)
        .disabled(disabled)
        .on_click(on_click)
}

/// `CheckList` : le titre, l'aide, puis les lignes — ou la phrase de la liste vide.
pub(super) fn check_list(title: String, hint: String, empty: String, rows: Vec<AnyElement>) -> Div {
    let list = if rows.is_empty() {
        div()
            .mt(px(8.0))
            .text_size(px(12.0))
            .text_color(theme::palette().text_tertiary)
            .child(empty)
    } else {
        div().mt(px(8.0)).flex().flex_col().gap(px(2.0)).children(rows)
    };
    labelled(title, hint).child(list)
}

/// Un choix d'un droit à quelques valeurs (`ChoiceRight` › `label`) : le bouton radio, le nom du
/// choix, la phrase qui dit ce qu'il fait ; le choix en vigueur sur un voile.
pub(super) fn choice_row(
    id: impl Into<SharedString>,
    label: String,
    detail: String,
    selected: bool,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id: SharedString = id.into();
    CheckRow::new(id, label, selected)
        .hint(detail)
        .round()
        .disabled(disabled)
        .on_click(on_click)
}

/// Une ligne d'information (`Note` d'Octave, « Restreint par… ») : une icône ET des mots.
pub(super) fn note(glyph: Icon, text: String, warning: bool) -> Div {
    let p = theme::palette();
    let ink = if warning { p.status_warning_fg } else { p.text_tertiary };
    div()
        .flex()
        .items_start()
        .gap(px(8.0))
        .text_size(px(13.0))
        .line_height(px(19.0))
        .text_color(ink)
        .child(div().mt(px(2.5)).flex_none().child(icon(glyph, px(14.0), ink)))
        .child(div().min_w_0().flex_1().child(text))
}

/// Une phrase discrète du corps d'une rubrique.
pub(super) fn quiet(text: String) -> Div {
    div()
        .text_size(px(13.0))
        .line_height(px(19.0))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}
