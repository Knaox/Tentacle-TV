//! Le TABLEAU : des colonnes nommées, des rangées — chaque cellule un texte, une pastille, ou un
//! contrôle qui enregistre aussitôt (les droits d'un compte) ; au bout de la rangée, ses gestes.
//! Une cellule en trop est ignorée, une cellule qui manque reste vide.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::{ViewAlign, ViewCell, ViewColumn, ViewEmpty, ViewRow};
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::components::ButtonSize;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

use crate::fields::FieldLayout;
use crate::look;
use crate::pane::Pane;
use crate::pane::forms::FieldSink;

/// La place réservée aux gestes d'une rangée.
const ACTIONS_WIDTH: f32 = 132.0;

/// La case d'une colonne : la première prend le reste ; les autres, la largeur de leur contenu
/// (`table_width.rs`).
fn cell_box(column: &ViewColumn, width: Option<f32>) -> Div {
    let cell = div().min_w_0().flex().items_center().gap(px(8.0));
    let cell = match width {
        None => cell.flex_1(),
        Some(width) => cell.flex_none().w(px(width)),
    };
    match column.align {
        ViewAlign::Start => cell,
        ViewAlign::End => cell.justify_end(),
    }
}

impl Pane {
    fn cell(&mut self, scope: &str, cell: &ViewCell, first: bool, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let p = theme::palette();
        let mut parts = Vec::new();
        match (&cell.text, &cell.badge) {
            // Un nom ET sa précision : la précision en LÉGENDE dessous (`rowheader` de la référence : le nom en
            // gras, `text-xs` tertiaire), pas une pastille à côté qui couperait le nom.
            (Some(text), Some(badge)) => parts.push(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .when(first, |name| name.font_weight(WEIGHT_SEMIBOLD))
                            .child(text.clone()),
                    )
                    .child(
                        div()
                            .mt(px(2.0))
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.0))
                            .line_height(px(16.0))
                            .text_color(p.text_tertiary)
                            .child(badge.label.clone()),
                    )
                    .into_any_element(),
            ),
            (text, badge) => {
                if let Some(text) = text {
                    parts.push(
                        div()
                            .min_w_0()
                            .truncate()
                            .when(first, |name| name.font_weight(WEIGHT_SEMIBOLD))
                            .child(text.clone())
                            .into_any_element(),
                    );
                }
                if let Some(badge) = badge {
                    parts.push(look::badge(badge).into_any_element());
                }
            }
        }
        if let Some(control) = &cell.control {
            let sink = control
                .change
                .as_deref()
                .cloned()
                .map_or(FieldSink::None, |change| FieldSink::Control { change });
            let set = self.field_set(
                &format!("ctl:{scope}"),
                std::slice::from_ref(control),
                FieldLayout::Inline,
                sink,
                cx,
            );
            parts.push(set.into_any_element());
        }
        parts
    }

    pub(super) fn table_node(
        &mut self,
        key: &str,
        columns: &[ViewColumn],
        rows: &[ViewRow],
        empty: Option<&ViewEmpty>,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let mut table = div().w_full().flex().flex_col();
        if rows.is_empty() {
            return match empty {
                Some(empty) => table.child(self.empty_block(key, empty, cx)),
                None => table,
            };
        }
        let with_actions = rows.iter().any(|row| !row.actions.is_empty());
        let mut head = div()
            .w_full()
            .px(px(12.0))
            .pb(px(8.0))
            .flex()
            .items_center()
            .gap(px(16.0))
            .text_size(px(12.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_tertiary);
        let widths: Vec<Option<f32>> = columns
            .iter()
            .enumerate()
            .map(|(index, column)| super::table_width::column_width(index, column, rows))
            .collect();
        for (column, width) in columns.iter().zip(&widths) {
            head = head.child(cell_box(column, *width).child(column.label.clone()));
        }
        if with_actions {
            head = head.child(div().flex_none().w(px(ACTIONS_WIDTH)));
        }
        table = table.child(head);
        for row in rows {
            let scope = format!("{key}/{}", row.id);
            let mut line = div()
                .id(look::id(&scope, "row"))
                .w_full()
                .min_h(px(48.0))
                .px(px(12.0))
                .py(px(8.0))
                .flex()
                .items_center()
                .gap(px(16.0))
                .border_t_1()
                .border_color(p.border_subtle)
                .text_size(px(14.0))
                .text_color(p.text_primary)
                .children(bench::probe(format!("ext.item.{}", row.id)));
            for (index, column) in columns.iter().enumerate() {
                let parts = match row.cells.get(index) {
                    Some(cell) => self.cell(&format!("{scope}/{}", column.key), cell, index == 0, cx),
                    None => Vec::new(),
                };
                line = line.child(cell_box(column, widths[index]).children(parts));
            }
            if with_actions {
                let mut tools = div()
                    .flex_none()
                    .w(px(ACTIONS_WIDTH))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(6.0));
                // Un seul geste : son bouton ; plusieurs : le menu « ⋯ ».
                tools = match row.actions.as_slice() {
                    [only] => tools.child(self.action_button_sized(only, &scope, ButtonSize::Small, cx)),
                    many => tools.children(self.action_menu(many, &scope, cx)),
                };
                line = line.child(tools);
            }
            if row.open.is_some() {
                line = line.hover(move |style| style.bg(p.fill_faint));
            }
            table = table.child(self.clickable(line, &scope, row.open.as_ref(), cx));
        }
        table
    }
}
