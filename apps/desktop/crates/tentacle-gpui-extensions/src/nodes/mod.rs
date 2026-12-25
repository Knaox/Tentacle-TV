//! Les NŒUDS d'une vue — la liste fermée du contrat v1 (23 sortes), chacun dessiné avec le kit.
//! Un nœud a une CLÉ : sa place dans la vue (« n.2.0 ») ; l'état d'interface (replié, déplié,
//! sélection, saisie) y est rangé et survit aux relectures. Rien n'est décidé ici : la vue dit, le
//! volet dessine, un geste repart par `Pane::act`.
mod admin_header;
mod arrival_rules;
mod arrival_words;
mod arrivals;
mod basic;
mod blocks;
pub mod buttons;
mod calendar;
mod card;
mod card_band;
mod card_motion;
mod card_shape;
mod card_stars;
mod card_tiles;
mod choice;
mod clickable;
mod columns;
mod extras;
mod filter_chips;
mod filters;
mod form;
mod grid;
mod header;
mod header_card;
mod header_veil;
mod hero_toggles;
mod journey;
mod list;
mod list_compact;
mod list_row;
mod list_thumb;
mod more;
mod progress;
mod rating;
mod reveal;
mod scene;
mod selection;
mod sequence;
mod settings;
mod steps;
mod table;
mod table_width;
mod tabs;
mod tabs_pinned;
mod tiles;
mod title_card;
mod title_dress;
mod toolbar;
mod tray;

use gpui::{AnyElement, Context, IntoElement, Window, div, prelude::*};
use tentacle_client::{ViewActionsStyle, ViewFiltersLook, ViewNode, ViewSectionLook, ViewTabsStyle};

use crate::pane::Pane;

pub(crate) use filters::section_scope;
pub(crate) use header::{POSTER, SHEET_RADIUS};
pub(crate) use hero_toggles::is_mark;
pub use reveal::Rise;
pub use scene::Decor;
pub(crate) use scene::coming_size;

impl Pane {
    pub(crate) fn node(
        &mut self,
        node: &ViewNode,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match node {
            ViewNode::Text {
                text,
                style,
                tone,
                clamp,
            } => self.text_node(key, text, *style, *tone, *clamp, cx).into_any_element(),
            // L'habit « réglages » (additif du 29/11) : les lignes groupées (`settings.rs`).
            ViewNode::Section {
                title,
                subtitle,
                children,
                look: Some(ViewSectionLook::Settings),
                ..
            } => self
                .settings_section(key, title.as_deref(), subtitle.as_deref(), children, window, cx)
                .into_any_element(),
            // L'habit « carte » (additif du 29/11) : un panneau bordé (`settings.rs`).
            ViewNode::Section {
                title,
                subtitle,
                children,
                look: Some(ViewSectionLook::Card),
                ..
            } => list_compact::inside_card(|| {
                self.card_section(key, title.as_deref(), subtitle.as_deref(), children, window, cx)
            })
            .into_any_element(),
            ViewNode::Section {
                title,
                subtitle,
                collapsed,
                actions,
                children,
                icon,
                look: None,
            } => self
                .section_node(
                    key,
                    title.as_deref(),
                    subtitle.as_deref(),
                    icon.as_deref(),
                    *collapsed,
                    actions,
                    children,
                    window,
                    cx,
                )
                .into_any_element(),
            ViewNode::Columns { children, aside } => self
                .columns_node(key, children, *aside == Some(true), None, window, cx)
                .into_any_element(),
            ViewNode::Header { .. } => self.header_node(key, node, window, cx).into_any_element(),
            ViewNode::Tabs {
                param,
                style,
                selected,
                tabs,
                sticky,
                ..
            } => {
                let bar = self.tabs_node(key, param, *style, selected.as_deref(), tabs, cx);
                if *sticky && self.is_page(cx) && *style == ViewTabsStyle::Tabs {
                    self.ui.sticky = Some((key.to_owned(), node.clone()));
                    div()
                        .relative()
                        .w_full()
                        .child(bar)
                        .child(self.sticky_probe(cx))
                        .into_any_element()
                } else {
                    bar.into_any_element()
                }
            }
            ViewNode::List { .. } => self.list_node(key, node, window, cx).into_any_element(),
            ViewNode::Grid { .. } => self.grid_node(key, node, false, window, cx).into_any_element(),
            ViewNode::Carousel { slides } => self.carousel_node(key, slides, cx).into_any_element(),
            ViewNode::Calendar { .. } => self.calendar_node(key, node, false, window, cx).into_any_element(),
            ViewNode::Rating { .. } => self.rating_node(key, node, cx).into_any_element(),
            ViewNode::Form {
                id,
                fields,
                submit,
                secondary,
            } => self.form_node(id, fields, submit, secondary, cx).into_any_element(),
            ViewNode::Filters {
                sections,
                result_count,
                live,
                look: Some(ViewFiltersLook::Chips),
                ..
            } => self
                .filter_chips(key, sections, *result_count, *live, cx)
                .into_any_element(),
            ViewNode::Filters {
                sections,
                result_count,
                live,
                ..
            } => self
                .filters_node(key, sections, *result_count, *live, false, cx)
                .into_any_element(),
            ViewNode::Table { columns, rows, empty } => self
                .table_node(key, columns, rows, empty.as_ref(), cx)
                .into_any_element(),
            ViewNode::Notice {
                tone,
                title,
                text,
                actions,
            } => self
                .notice_node(key, *tone, title.as_deref(), text, actions, cx)
                .into_any_element(),
            ViewNode::Stats { items } => blocks::stats(items).into_any_element(),
            ViewNode::Facts { rows } if columns::in_aside() => blocks::facts_compact(rows).into_any_element(),
            ViewNode::Facts { rows } if list_compact::in_card() => blocks::facts_grid(rows).into_any_element(),
            ViewNode::Facts { rows } => blocks::facts(rows).into_any_element(),
            ViewNode::Progress { progress } => self.progress_bar(progress, true).into_any_element(),
            ViewNode::Steps { items } => self.steps_node(key, items, window, cx).into_any_element(),
            ViewNode::Code { text, copy } => self.code_node(key, text, *copy, cx).into_any_element(),
            ViewNode::Image { image, caption } => {
                self.image_node(key, image, caption.as_deref(), cx).into_any_element()
            }
            ViewNode::Actions {
                items,
                style: ViewActionsStyle::Tiles,
            } => self.action_tiles(items, key, cx).into_any_element(),
            ViewNode::Actions { items, .. } => self
                .action_row(items, key, cx)
                .map_or_else(|| div().into_any_element(), IntoElement::into_any_element),
            ViewNode::Empty { empty } => self.empty_block(key, empty, cx).into_any_element(),
            ViewNode::Divider => basic::divider().into_any_element(),
        }
    }
}
