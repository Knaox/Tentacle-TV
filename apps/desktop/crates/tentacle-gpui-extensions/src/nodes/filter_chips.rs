//! LES FILTRES EN PUCES (`filters.look: "chips"`) : une puce par section, son résumé dedans ; elle s'ouvre sur ses
//! champs, juste dessous. Une puce allumée dit un filtre posé ; « Effacer » les retire tous. `live` : chaque choix
//! relit la vue ; sinon le pied de la puce applique (« Voir N résultats »).
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::ViewFilterSection;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Chip, dropdown, menu, scroll_rows};
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{bench, i18n, t};

use super::filters::section_scope;
use crate::fields::{FieldLayout, is_posed};
use crate::look;
use crate::pane::Pane;
use crate::pane::forms::FieldSink;

const PANEL: f32 = 340.0;
/// Les champs défilent au-delà ; le titre et le pied restent en place.
const FIELDS: f32 = 384.0;

impl Pane {
    pub(super) fn filter_chips(
        &mut self,
        key: &str,
        sections: &[ViewFilterSection],
        result_count: Option<u32>,
        live: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        self.remember_panel(key, sections, result_count);
        let mut row = div()
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .children(bench::probe("ext.filters"));
        let mut posed_any = false;
        for (index, section) in sections.iter().enumerate() {
            let scope = section_scope(key, index, section);
            // Les champs existent avant qu'on ouvre leur puce : « Effacer » les rend tous.
            let sink = FieldSink::Filters {
                key: key.to_owned(),
                live,
            };
            self.field_set(&scope, &section.fields, FieldLayout::Panel, sink, cx);
            let posed = section
                .fields
                .iter()
                .any(|field| is_posed(field, &self.control_value(&scope, field, cx)));
            posed_any |= posed;
            row = row.child(self.filter_chip(key, index, section, posed, result_count, live, cx));
        }
        if posed_any {
            let owner = key.to_owned();
            row = row.child(
                Button::new(look::id(key, "chips-clear"), t!("extensionViews:clear"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Small)
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        pane.ui.menu = None;
                        pane.clear_filters(&owner, cx);
                    })),
            );
        }
        row
    }

    #[allow(clippy::too_many_arguments)]
    fn filter_chip(
        &mut self,
        key: &str,
        index: usize,
        section: &ViewFilterSection,
        posed: bool,
        result_count: Option<u32>,
        live: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let menu_key = format!("{key}/chip-{index}");
        let open = self.ui.menu.as_deref() == Some(menu_key.as_str());
        let name = section
            .title
            .clone()
            .or_else(|| section.fields.first().map(|field| field.label.clone()))
            .unwrap_or_default();
        // Posé, le filtre se lit dans sa puce : « Genres : Action, Drame ».
        let label = match section.summary.as_ref().filter(|_| posed) {
            Some(summary) => format!("{name} : {summary}"),
            None => name.clone(),
        };
        let (toggle, closing, owner) = (menu_key.clone(), menu_key.clone(), key.to_owned());
        let chip = Chip::new(look::id(key, &format!("chip-{index}")), label)
            .on(posed)
            .opens()
            .on_click(cx.listener(move |pane, _, _, cx| {
                let shown = pane.ui.menu.as_deref() == Some(toggle.as_str());
                pane.ui.menu = (!shown).then(|| toggle.clone());
                cx.notify();
            }));
        let content = open.then(|| {
            let sink = FieldSink::Filters {
                key: key.to_owned(),
                live,
            };
            let set = self.field_set(
                &section_scope(key, index, section),
                &section.fields,
                FieldLayout::Panel,
                sink,
                cx,
            );
            let foot = (!live).then(|| self.chip_foot(key, result_count, cx));
            div()
                .w(px(PANEL))
                .p(px(12.0))
                .flex()
                .flex_col()
                .gap(px(14.0))
                .children(bench::probe("ext.filters.chip"))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(WEIGHT_650)
                        .text_color(p.text_primary)
                        .child(name),
                )
                .child(scroll_rows("fields", FIELDS, [set]))
                .children(foot)
        });
        let body = menu().children(content);
        dropdown(
            look::id(key, &format!("chip-menu-{index}")),
            open,
            chip,
            body,
            cx.listener(move |pane, _, _, cx| {
                // Refermer la puce, c'est garder ce qu'on y a choisi.
                if pane.ui.menu.as_deref() == Some(closing.as_str()) {
                    pane.ui.menu = None;
                    pane.apply_filters(&owner, cx);
                    cx.notify();
                }
            }),
        )
    }

    fn chip_foot(&mut self, key: &str, result_count: Option<u32>, cx: &mut Context<Self>) -> Div {
        let label = match result_count {
            Some(count) => t!("extensionViews:results", count = count, n = i18n::number(count.into())),
            None => t!("extensionViews:apply"),
        };
        let pending = self.filters_pending(key, cx);
        let owner = key.to_owned();
        div().w_full().flex().justify_end().child(
            Button::new(look::id(key, "chip-apply"), label)
                .variant(if pending {
                    ButtonVariant::Solid
                } else {
                    ButtonVariant::Soft
                })
                .size(ButtonSize::Small)
                .on_click(cx.listener(move |pane, _, _, cx| {
                    pane.ui.menu = None;
                    pane.apply_filters(&owner, cx);
                })),
        )
    }
}
