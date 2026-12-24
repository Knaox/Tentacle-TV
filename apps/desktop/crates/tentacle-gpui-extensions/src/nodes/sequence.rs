//! L'ENCHAÎNEMENT des nœuds d'un corps : ce qui se dessine ensemble (une rangée d'outils, un intertitre et sa phrase,
//! une note sous ses lignes), ce qui s'écoule à côté d'une colonne, l'air entre deux sections.
use gpui::{AnyElement, Context, IntoElement, Window, div, prelude::*, px};
use tentacle_client::{ViewNode, ViewTextStyle};

use super::{basic, toolbar};
use crate::pane::Pane;

impl Pane {
    /// Les nœuds d'un corps, dans l'ordre, à partir du rang `from` ; `key` : la clé du parent.
    pub(crate) fn nodes(
        &mut self,
        nodes: &[ViewNode],
        key: &str,
        from: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut out = Vec::with_capacity(nodes.len());
        let mut index = from;
        while index < nodes.len() {
            // Des outils voisins (segmenté, recherche compacte, « Filtres avancés ») : une même rangée.
            let run = toolbar::run_len(&nodes[index..]);
            if run >= 2 {
                let next = nodes.get(index + run);
                out.push(self.tool_row(&nodes[index..index + run], next, key, index, window, cx));
                index += run;
                continue;
            }
            let node = &nodes[index];
            let (here, there) = (format!("{key}.{index}"), format!("{key}.{}", index + 1));
            let next = nodes.get(index + 1);
            match (node, next) {
                // Un calendrier vide suivi de l'état vide de la vue : elle le dit, pas nous deux.
                (ViewNode::Calendar { .. }, _) => {
                    let said = matches!(next, Some(ViewNode::Empty { .. }));
                    out.push(self.calendar_node(&here, node, said, window, cx).into_any_element());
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
                // Des lignes de corps puis une phrase : la phrase est une NOTE sous elles (la perspective sous les
                // sorties d'une fiche, `text-xs text-content-tertiary mt-3` de la référence) — plus petite, en retrait.
                (
                    ViewNode::Text {
                        style: ViewTextStyle::Body,
                        ..
                    },
                    Some(ViewNode::Text {
                        style: ViewTextStyle::Caption,
                        text,
                        tone,
                        ..
                    }),
                ) => {
                    out.push(self.node(node, &here, window, cx));
                    out.push(basic::footnote(text, *tone).into_any_element());
                    index += 1;
                }
                // Des colonnes à colonne de CÔTÉ suivies d'autres nœuds (la fiche d'un titre : la saga, les similaires) :
                // ces nœuds S'ÉCOULENT dans la colonne principale, à côté de la colonne de côté — jamais un trou sous une
                // colonne principale plus courte que l'autre (L-12). Chacun garde SA clé (sa place dans ce corps).
                (
                    ViewNode::Columns {
                        children,
                        aside: Some(true),
                    },
                    Some(_),
                ) => {
                    let after = (&nodes[index + 1..], key, index + 1);
                    out.push(
                        self.columns_node(&here, children, true, Some(after), window, cx)
                            .into_any_element(),
                    );
                    break;
                }
                (ViewNode::Section { title, .. }, _) if key == "n" => {
                    let scope = format!("section/{here}/{}", title.as_deref().unwrap_or_default());
                    let places = self.ui.rows.clone();
                    let far = places.far_height(&scope, window);
                    let block = match far {
                        // Loin de l'écran, une section n'est qu'une cale de sa hauteur (dix rangées de vingt affiches).
                        Some(height) => {
                            self.ui.skipped = true;
                            div().h(px(height))
                        }
                        // Deux SECTIONS voisines d'une page respirent : 48 entre elles (24 ailleurs).
                        None => div()
                            .when(index > from && title.is_some(), |block| block.pt(px(24.0)))
                            .child(self.node(node, &here, window, cx)),
                    };
                    let probe = places.probe(scope, far.is_some(), window);
                    out.push(block.w_full().relative().child(probe).into_any_element());
                }
                _ => out.push(self.node(node, &here, window, cx)),
            }
            index += 1;
        }
        out
    }
}
