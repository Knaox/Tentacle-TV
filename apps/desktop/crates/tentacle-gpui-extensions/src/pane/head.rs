//! LA TÊTE d'un volet : son nom en géant et sa phrase à gauche ; à droite, au pied du nom, la recherche de la
//! page et ses gestes. Posée sur une scène, elle se fait petite : c'est le titre montré qui est géant.
use gpui::{AnyElement, Context, Div, Window, div, prelude::*, px};
use tentacle_client::{ViewDocument, ViewFieldKind, ViewNode, ViewTabsStyle};
use tentacle_gpui_kit::components::{IconButton, TitleSize, modal, round_back, title};
use tentacle_gpui_kit::{Icon, bench, theme};

use super::{Pane, PaneKind};
use crate::fields::FieldLayout;
use crate::pane::forms::FieldSink;
use crate::parts::spinner;

/// La recherche posée en tête de page.
const SEARCH: f32 = 380.0;

/// Ce qui ouvre une page à onglets : la recherche et la barre, par leur rang dans le corps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lead {
    pub search: Option<usize>,
    pub tabs: usize,
}

/// Un nœud qui n'est qu'un champ de recherche à effet immédiat.
fn is_search(node: &ViewNode) -> bool {
    let ViewNode::Filters {
        live: true, sections, ..
    } = node
    else {
        return false;
    };
    let mut fields = sections.iter().flat_map(|section| section.fields.iter());
    fields.next().is_some_and(|field| field.kind == ViewFieldKind::Search) && fields.next().is_none()
}

/// La barre d'onglets ACCROCHÉE d'une page, si elle ouvre le corps : rien avant elle, ou la recherche. PUR, testé.
pub(crate) fn lead_of(body: &[ViewNode]) -> Option<Lead> {
    let tabs = body
        .iter()
        .position(|node| matches!(node, ViewNode::Tabs { sticky: true, style, .. } if *style == ViewTabsStyle::Tabs))?;
    match tabs {
        0 => Some(Lead { search: None, tabs }),
        1 if is_search(&body[0]) => Some(Lead { search: Some(0), tabs }),
        _ => None,
    }
}

impl Pane {
    /// La recherche de la page, compacte ; ⌘K y mène.
    fn head_search(&mut self, node: &ViewNode, key: &str, cx: &mut Context<Self>) -> Option<Div> {
        let ViewNode::Filters { sections, live, .. } = node else {
            return None;
        };
        let section = sections.first()?;
        let sink = FieldSink::Filters {
            key: key.to_owned(),
            live: *live,
        };
        let scope = crate::nodes::section_scope(key, 0, section);
        let set = self.field_set(&scope, &section.fields, FieldLayout::Head, sink, cx);
        Some(div().flex_none().w(px(SEARCH)).max_w_full().child(set))
    }

    /// `on_scene` : posée sur l'image d'une scène.
    pub(crate) fn head(
        &mut self,
        doc: &ViewDocument,
        lead: Option<Lead>,
        on_scene: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let in_sheet = self.in_sheet(cx);
        let size = match (in_sheet, on_scene) {
            (false, false) => TitleSize::D1,
            _ => TitleSize::D2,
        };
        let room = self.content_width(doc, window) * if doc.width.is_some() { 1.0 } else { 0.62 };
        let busy = self.is_busy() || self.stale;
        // La scène montre déjà le nom de la page en géant : il ne se redit pas au-dessus.
        let told = on_scene && matches!(doc.body.first(), Some(ViewNode::Header { title, .. }) if *title == doc.title);
        let name = div().flex().items_center().gap(px(14.0)).child(
            title(doc.title.clone(), size)
                .max_width(if in_sheet { px(720.0) } else { room })
                .lines(2)
                .color(p.text_primary),
        );
        let mut words = div()
            .min_w_0()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(14.0))
            // La place d'un titre court : des boutons trop nombreux passent dessous, jamais sur lui.
            .when(!in_sheet, |words| words.flex_basis(px(400.0)))
            .children((!told).then_some(name));
        if let Some(subtitle) = doc.subtitle.as_ref().filter(|_| !on_scene) {
            words = words.child(
                div()
                    .max_w(px(640.0))
                    .text_size(px(15.5))
                    .line_height(px(23.0))
                    .text_color(p.text_secondary)
                    .child(subtitle.clone()),
            );
        }
        let mut tools = div()
            .flex_none()
            .max_w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.0));
        let mut tooled = busy;
        if busy {
            tools = tools
                .child(spinner("ext-busy", 18.0, p.text_tertiary))
                .children(bench::probe("ext.busy"));
        }
        if let Some(at) = lead.and_then(|lead| lead.search)
            && let Some(search) = self.head_search(&doc.body[at], &format!("n.{at}"), cx)
        {
            // Sur une scène, son champ a son fond : l'image passerait au travers.
            tools = tools.child(search.when(on_scene, |search| {
                search.rounded(theme::RADIUS_PILL).bg(theme::hex_alpha(0x09090D, 0.62))
            }));
            tooled = true;
        }
        for action in &doc.toolbar {
            tools = tools.child(self.action_button(action, "toolbar", cx));
            tooled = true;
        }
        if in_sheet {
            // La croix ferme la FEUILLE, quel que soit le volet montré dedans.
            tools = tools.child(IconButton::new("ext-sheet-close", Icon::X).on_click(|_, _, cx| modal::close(cx)));
            tooled = true;
        }
        let mut row = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_end()
            .justify_between()
            .gap_x(px(24.0))
            .gap_y(px(18.0));
        if in_sheet {
            row = row.flex_nowrap().items_start();
        }
        // Dans une feuille, une page empilée a son Retour ; ailleurs c'est celui de la coquille.
        if self.kind == PaneKind::Stacked && !self.is_page(cx) {
            row = row.child(round_back("ext-back", false).on_click(cx.listener(|pane, _, _, cx| pane.close(cx))));
        }
        row.child(words).when(tooled, |row| row.child(tools))
    }

    /// La barre d'onglets de la page, sous sa tête.
    pub(crate) fn lead_tabs(
        &mut self,
        doc: &ViewDocument,
        lead: Lead,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.node(&doc.body[lead.tabs], &format!("n.{}", lead.tabs), window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::{Lead, lead_of};
    use tentacle_client::{ViewAlign, ViewNode, ViewTabsStyle};

    fn tabs(sticky: bool) -> ViewNode {
        ViewNode::Tabs {
            param: "tab".into(),
            style: ViewTabsStyle::Tabs,
            selected: None,
            tabs: Vec::new(),
            sticky,
            align: ViewAlign::Start,
        }
    }

    #[test]
    fn only_a_sticky_bar_that_opens_the_page_joins_its_head() {
        let only = Lead { search: None, tabs: 0 };
        assert_eq!(lead_of(&[tabs(true), ViewNode::Divider]), Some(only));
        assert_eq!(lead_of(&[tabs(false)]), None);
        assert_eq!(lead_of(&[ViewNode::Divider, tabs(true)]), None);
        assert_eq!(lead_of(&[]), None);
    }
}
