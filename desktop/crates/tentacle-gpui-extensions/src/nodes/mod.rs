//! Les NŒUDS d'une vue — la liste fermée du contrat v1 (23 sortes), chacun dessiné avec le kit.
//! Un nœud a une CLÉ : sa place dans la vue (« n.2.0 ») ; l'état d'interface (replié, déplié,
//! sélection, saisie) y est rangé et survit aux relectures. Rien n'est décidé ici : la vue dit, le
//! volet dessine, un geste repart par `Pane::act`.
mod basic;
mod blocks;
pub mod buttons;
mod calendar;
mod card;
mod carousel;
mod extras;
mod filters;
mod form;
mod grid;
mod header;
mod list;
mod more;
mod progress;
mod rating;
mod selection;
mod table;
mod tabs;
mod tiles;
mod tray;

use gpui::{AnyElement, Context, IntoElement, Window, div, prelude::*, px};
use tentacle_client::{ViewActionsStyle, ViewNode, ViewTabsStyle, ViewTextStyle};

use crate::pane::Pane;

impl Pane {
    /// Les nœuds d'un corps, dans l'ordre ; `key` : la clé du parent.
    pub(crate) fn nodes(
        &mut self,
        nodes: &[ViewNode],
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut out = Vec::with_capacity(nodes.len());
        let mut index = 0;
        while index < nodes.len() {
            let node = &nodes[index];
            let (here, there) = (format!("{key}.{index}"), format!("{key}.{}", index + 1));
            let next = nodes.get(index + 1);
            match (node, next) {
                // Un calendrier vide suivi de l'état vide de la vue : elle le dit, pas nous deux.
                (ViewNode::Calendar { .. }, _) => {
                    let said = matches!(next, Some(ViewNode::Empty { .. }));
                    out.push(self.calendar_node(&here, node, said, cx).into_any_element());
                }
                // Un intertitre et sa phrase : serrés, un seul bloc.
                (
                    ViewNode::Text {
                        style: ViewTextStyle::Heading | ViewTextStyle::Title,
                        ..
                    },
                    Some(
                        phrase @ ViewNode::Text {
                            style: ViewTextStyle::Caption,
                            ..
                        },
                    ),
                ) => {
                    let (title, phrase) = (
                        self.node(node, &here, window, cx),
                        self.node(phrase, &there, window, cx),
                    );
                    out.push(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(title)
                            .child(phrase)
                            .into_any_element(),
                    );
                    index += 1;
                }
                // Le segmenté d'une page et le bouton de ses filtres : une même rangée d'outils.
                (
                    ViewNode::Tabs {
                        style: ViewTabsStyle::Segmented,
                        ..
                    },
                    Some(
                        filters @ ViewNode::Filters {
                            live: false, sections, ..
                        },
                    ),
                ) if sections.iter().any(|section| section.title.is_some()) => {
                    let (tabs, filters) = (
                        self.node(node, &here, window, cx),
                        self.node(filters, &there, window, cx),
                    );
                    out.push(
                        div()
                            .w_full()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(10.0))
                            .child(tabs)
                            .child(filters)
                            .into_any_element(),
                    );
                    index += 1;
                }
                _ => out.push(self.node(node, &here, window, cx)),
            }
            index += 1;
        }
        out
    }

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
            ViewNode::Section {
                title,
                subtitle,
                collapsed,
                actions,
                children,
                icon,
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
            ViewNode::Columns { children } => self.columns_node(key, children, window, cx).into_any_element(),
            ViewNode::Header { .. } => self.header_node(key, node, cx).into_any_element(),
            ViewNode::Tabs {
                param,
                style,
                selected,
                tabs,
                sticky,
            } => {
                let bar = self.tabs_node(key, param, *style, selected.as_deref(), tabs, cx);
                if *sticky && self.kind == crate::pane::PaneKind::Page && *style == ViewTabsStyle::Tabs {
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
            ViewNode::Grid { .. } => self.grid_node(key, node, false, cx).into_any_element(),
            ViewNode::Carousel { slides } => self.carousel_node(key, slides, cx).into_any_element(),
            ViewNode::Calendar { .. } => self.calendar_node(key, node, false, cx).into_any_element(),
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
            } => self
                .filters_node(key, sections, *result_count, *live, cx)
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
