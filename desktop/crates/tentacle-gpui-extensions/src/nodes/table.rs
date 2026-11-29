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

fn cell_box(column: &ViewColumn, first: bool) -> Div {
    let cell = div().min_w_0().flex().items_center().gap(px(8.0));
    // La première colonne nomme la rangée : elle prend deux parts.
    let cell = if first {
        cell.flex_grow(2.0).flex_shrink(1.0).flex_basis(px(0.0))
    } else {
        cell.flex_1()
    };
    match column.align {
        ViewAlign::Start => cell,
        ViewAlign::End => cell.justify_end(),
    }
}

impl Pane {
    fn cell(&mut self, scope: &str, cell: &ViewCell, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let mut parts = Vec::new();
        if let Some(text) = &cell.text {
            parts.push(div().min_w_0().truncate().child(text.clone()).into_any_element());
        }
        if let Some(badge) = &cell.badge {
            parts.push(look::badge(badge).into_any_element());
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
        for (index, column) in columns.iter().enumerate() {
            head = head.child(cell_box(column, index == 0).child(column.label.clone()));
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
                    Some(cell) => self.cell(&format!("{scope}/{}", column.key), cell, cx),
                    None => Vec::new(),
                };
                line = line.child(cell_box(column, index == 0).children(parts));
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
