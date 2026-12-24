//! La RANGÉE D'OUTILS : des nœuds compacts voisins — un segmenté, une recherche seule, le bouton
//! « Filtres avancés » — se posent sur UNE ligne, comme les barres de la référence (« Mes demandes » :
//! [recherche][Tout · Films · Séries] ; le catalogue : [type][Filtres avancés] ; le calendrier :
//! [portée] … [Semaine · Liste · Mois][Filtres avancés]). Ceux qui disent `align: "end"` sont poussés
//! au bout de la ligne. Un outil seul garde sa pose (la grande recherche d'un hub).
use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use tentacle_client::{ViewAlign, ViewFieldKind, ViewFiltersLook, ViewNode, ViewTabsStyle};

use crate::pane::Pane;

/// Un nœud qui se range dans une rangée d'outils.
fn is_tool(node: &ViewNode) -> bool {
    match node {
        ViewNode::Tabs {
            style: ViewTabsStyle::Segmented,
            sticky: false,
            ..
        } => true,
        // Des puces, une par section : elles ont leur rangée.
        ViewNode::Filters {
            look: Some(ViewFiltersLook::Chips),
            ..
        } => false,
        // Le bouton du panneau des filtres.
        ViewNode::Filters {
            live: false, sections, ..
        } => sections.iter().any(|section| section.title.is_some()),
        // Une recherche ou un sélecteur SEUL, à effet immédiat.
        ViewNode::Filters {
            live: true, sections, ..
        } => {
            let mut fields = sections.iter().flat_map(|section| section.fields.iter());
            let single = fields.next().filter(|_| fields.next().is_none());
            sections.iter().all(|section| section.title.is_none())
                && single.is_some_and(|field| matches!(field.kind, ViewFieldKind::Search | ViewFieldKind::Select))
        }
        _ => false,
    }
}

/// Combien de nœuds, au début de `nodes`, forment une rangée d'outils.
pub(super) fn run_len(nodes: &[ViewNode]) -> usize {
    nodes.iter().take_while(|node| is_tool(node)).count()
}

fn align(node: &ViewNode) -> ViewAlign {
    match node {
        ViewNode::Tabs { align, .. } | ViewNode::Filters { align, .. } => *align,
        _ => ViewAlign::Start,
    }
}

impl Pane {
    /// La rangée : `run` (au moins deux outils), `first` : le rang du premier dans son corps.
    pub(super) fn tool_row(
        &mut self,
        run: &[ViewNode],
        next: Option<&ViewNode>,
        key: &str,
        first: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (mut start, mut end) = (Vec::new(), Vec::new());
        for (offset, node) in run.iter().enumerate() {
            let here = format!("{key}.{}", first + offset);
            let element = match node {
                ViewNode::Filters {
                    sections,
                    result_count,
                    live,
                    ..
                } => self
                    .filters_node(&here, sections, *result_count, *live, true, cx)
                    .into_any_element(),
                _ => self.node(node, &here, window, cx),
            };
            if align(node) == ViewAlign::End {
                end.push(element);
            } else {
                start.push(element);
            }
        }
        // La liste que cette rangée filtre (la section qui suit, la collection en tête) : son entrée du mode
        // sélection monte au bout de la rangée (`RequestsToolbar` : « Sélectionner » à droite).
        let lifted = match next {
            Some(ViewNode::Section { children, .. }) => match children.first() {
                Some(ViewNode::List {
                    select: Some(select), ..
                }) if !select.actions.is_empty() => Some(format!("{key}.{}.0", first + run.len())),
                _ => None,
            },
            _ => None,
        };
        if let Some(list) = lifted {
            self.ui.lifted_select = Some(list.clone());
            end.push(self.select_toggle(&list, true, cx));
        }
        // `gap-2` de la référence ; les outils du bout, après un ressort.
        div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .children(start)
            .when(!end.is_empty(), |row| row.child(div().flex_1()).children(end))
            .into_any_element()
    }
}
