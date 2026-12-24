//! Les COLONNES (`columns`) : à parts égales, chacune à sa hauteur — ou, `aside`, une colonne principale et une
//! colonne de côté (la fiche d'un titre de la référence : synopsis, distribution | sorties, fiche).
use gpui::{AnyElement, Context, Div, Window, div, prelude::*, px};
use tentacle_client::ViewNode;
use tentacle_gpui_kit::theme;

use crate::pane::Pane;

thread_local! {
    /// Vrai pendant le dessin d'une colonne de CÔTÉ : ses faits prennent l'habit de la fiche (`DetailInfo`).
    static ASIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Le dessin en cours est-il celui d'une colonne de côté ?
pub(super) fn in_aside() -> bool {
    ASIDE.get()
}

impl Pane {
    /// `aside` : la DERNIÈRE colonne est une colonne de côté (`TitleSheet` de la référence : 320 de large, chaque
    /// section en PANNEAU — `rounded-3xl bg-surface-1` cerclé, 24 de marge).
    /// `after` : les nœuds qui SUIVENT ces colonnes dans leur corps (`(nœuds, clé du corps, place du premier)`) —
    /// ils s'écoulent sous la colonne principale, à côté de la colonne de côté (L-12).
    pub(super) fn columns_node(
        &mut self,
        key: &str,
        children: &[ViewNode],
        aside: bool,
        after: Option<(&[ViewNode], &str, usize)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let last = children.len().saturating_sub(1);
        let mut row = div().w_full().flex().items_start().gap(px(24.0));
        for (index, child) in children.iter().enumerate() {
            let here = format!("{key}.{index}");
            if aside && index == last {
                row = row.child(self.aside_column(&here, child, window, cx));
                continue;
            }
            let mut column = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(self.node(child, &here, window, cx));
            // La suite du corps, dans la PREMIÈRE colonne seulement.
            if let (0, Some((nodes, parent, start))) = (index, after) {
                let rest = nodes
                    .iter()
                    .enumerate()
                    .map(|(at, node)| self.node(node, &format!("{parent}.{}", start + at), window, cx))
                    .collect::<Vec<_>>();
                column = column.child(
                    div()
                        .w_full()
                        .min_w_0()
                        .pt(px(24.0))
                        .flex()
                        .flex_col()
                        .gap(px(40.0))
                        .children(rest),
                );
            }
            row = row.child(column);
        }
        row
    }

    fn aside_column(&mut self, key: &str, child: &ViewNode, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let panel = |content: AnyElement| {
            div()
                .w_full()
                .p(px(24.0))
                .rounded(theme::RADIUS_3XL)
                .bg(p.surface_1)
                .border_1()
                .border_color(p.border_subtle)
                .child(content)
        };
        let mut column = div().flex_none().w(px(320.0)).flex().flex_col().gap(px(16.0));
        ASIDE.set(true);
        // Une section sans titre : ses enfants sont les panneaux ; sinon la colonne entière en est un.
        match child {
            ViewNode::Section {
                title: None, children, ..
            } => {
                for (index, inner) in children.iter().enumerate() {
                    let content = self.node(inner, &format!("{key}.{index}"), window, cx);
                    column = column.child(panel(content));
                }
            }
            _ => column = column.child(panel(self.node(child, key, window, cx))),
        }
        ASIDE.set(false);
        column
    }
}
