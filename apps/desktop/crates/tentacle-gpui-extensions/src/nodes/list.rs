//! La LISTE : ses lignes (`list_row.rs`) sur une ou deux colonnes, ou en mur d'affiches quand elles arrivent
//! (`arrivals.rs`) ; longue, elle se fenêtre.
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::{MoreKind, ViewListItem, ViewNode, ViewThumb};
use tentacle_gpui_kit::theme;

use crate::pane::{Pane, rows};

/// La largeur à partir de laquelle une liste à affiches se met sur deux colonnes, et l'écart entre elles.
const PAIRS_FROM: f32 = 860.0;
const PAIRS_GAP: f32 = 16.0;

/// Le côté de la vignette d'une ligne.
pub(super) const THUMB: f32 = 56.0;

impl Pane {
    pub(super) fn list_node(&mut self, key: &str, node: &ViewNode, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let ViewNode::List {
            items,
            empty,
            more,
            select,
            thumb,
            look,
            ..
        } = node
        else {
            return div();
        };
        let extra: Vec<ViewListItem> = self.ui.more.get(key).map(|more| more.list.clone()).unwrap_or_default();
        // Dans une carte, la liste SERRÉE (`list_compact.rs`) : des lignes jointives séparées d'un filet.
        let compact = super::list_compact::in_card();
        let mut list = div()
            .w_full()
            .flex()
            .flex_col()
            .when(!compact, |list| list.gap(px(6.0)));
        if items.is_empty() && extra.is_empty() {
            return match empty {
                Some(empty) => list.child(self.empty_block(key, empty, cx)),
                None => list,
            };
        }
        list = list
            .children(self.collection_head(key, select.as_ref(), cx))
            .children(self.selection_bar(key, select.as_ref(), cx));
        // Des affiches qui arrivent : le mur (sa largeur se mesure ; à la première image, celle de la page).
        if !compact && tentacle_client::view_wall::is_wall(*look, *thumb, items) {
            let width = self.block_width(key, window);
            let all: Vec<&ViewListItem> = items.iter().chain(extra.iter()).collect();
            return list
                .relative()
                .child(self.width_probe(key, cx))
                .child(self.arrivals(key, &all, width, window, cx))
                .children(self.more_footer(key, more.as_ref(), MoreKind::List, cx));
        }
        // Une liste à affiches d'une page large se lit sur DEUX colonnes, si ses phrases sont courtes.
        let width = self.block_width(key, window);
        let short = |item: &ViewListItem| {
            item.controls.is_empty()
                && item
                    .text
                    .as_ref()
                    .is_none_or(|text| !text.contains('\n') && text.chars().count() <= 120)
        };
        let pairs = !compact && *thumb == ViewThumb::Poster && width >= PAIRS_FROM && items.iter().all(short);
        let p = theme::palette();
        // Une longue liste se FENÊTRE : loin de l'écran, une ligne n'est qu'une cale de sa hauteur (H-5).
        let places = (items.len() + extra.len() >= rows::MIN_ROWS).then(|| self.ui.rows.clone());
        // Une liste à vignettes garde la place de chacune : une ligne sans image a son cadre (retour du 05/12).
        let framed = items.iter().chain(extra.iter()).any(|item| item.image.is_some());
        let mut rows: Vec<Div> = Vec::with_capacity(items.len() + extra.len());
        for (index, item) in items.iter().chain(extra.iter()).enumerate() {
            let row = match &places {
                Some(places) => {
                    let scope = format!("{key}/{}", item.id);
                    let far = places.far_height(&scope, window);
                    let row = match far {
                        Some(height) => div().w_full().flex_none().h(px(height)),
                        None => self.list_row(key, item, (*thumb, framed), compact, window, cx),
                    };
                    row.relative().child(places.probe(scope, far.is_some(), window))
                }
                None => self.list_row(key, item, (*thumb, framed), compact, window, cx),
            };
            let row = row.when(compact && index > 0, |row| {
                row.border_t_1().border_color(p.border_subtle)
            });
            rows.push(if pairs {
                row.flex_none().w(px(((width - PAIRS_GAP) / 2.0).floor()))
            } else {
                row
            });
        }
        list = if pairs {
            list.relative().child(self.width_probe(key, cx)).child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap_x(px(PAIRS_GAP))
                    .gap_y(px(6.0))
                    .children(rows),
            )
        } else {
            list.relative().child(self.width_probe(key, cx)).children(rows)
        };
        list.children(self.more_footer(key, more.as_ref(), MoreKind::List, cx))
    }
}
