//! LES GRANDES AFFICHES de Mes favoris : peu de titres, montrés en grand, posés à des hauteurs différentes
//! comme sur un mur. Au-delà de douze, ou regroupés, la grille ordinaire.
use gpui::{AnyElement, Context, Div, Entity, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::near::Reach;

use super::ListPage;
use crate::library::grid::{self, GAP};

/// Plus de titres que cela : la grille.
const MOST: usize = 12;
/// La plus petite de ces affiches, et la plus grande.
const LEAST: f32 = 210.0;
const WIDEST: f32 = 300.0;
/// Le décalage de chaque colonne (`[0, 46, 14, 64]`).
const STEPS: [f32; 4] = [0.0, 46.0, 14.0, 64.0];

/// Tient-on sur le mur ? PUR.
pub(super) fn fits(count: usize) -> bool {
    (1..=MOST).contains(&count)
}

/// Les colonnes du mur et leur largeur, dans une page large de `width`. PUR.
fn columns(count: usize, width: f32) -> (usize, f32) {
    let most = (((width + GAP) / (LEAST + GAP)) as usize).max(1);
    // À l'aise, quatre par ligne ; une fenêtre très large en prend une de plus.
    let columns = count.min(most).min(if width > 1500.0 { 5 } else { 4 });
    (
        columns,
        ((width - GAP * (columns - 1) as f32) / columns as f32).min(WIDEST),
    )
}

impl ListPage {
    pub(super) fn wall(&self, cards: &[Entity<TitleCard>], width: f32, cx: &mut Context<Self>) -> Div {
        let (columns, card_width) = columns(cards.len(), width);
        let over = Self::watcher(cx);
        // Par COLONNE : chacune garde son décalage jusqu'en bas.
        let stacks = (0..columns).map(|column| {
            let stack: Vec<AnyElement> = (cards.iter().skip(column).step_by(columns))
                .map(|card| {
                    card.update(cx, |card, cx| card.set_width(px(card_width), cx));
                    grid::cell(card, Reach::Close, &over, cx)
                })
                .collect();
            div()
                .id(SharedString::from(format!("favorites.column.{column}")))
                .mt(px(STEPS[column % STEPS.len()]))
                .flex_none()
                .w(px(card_width))
                .flex()
                .flex_col()
                .gap(px(34.0))
                .children(stack)
        });
        div().flex().items_start().gap(px(GAP)).children(stacks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_favorites_fill_the_page_and_one_does_not() {
        let (count, width) = columns(4, 1140.0);
        assert_eq!(count, 4);
        assert!((width - 274.5).abs() < 0.1);
        assert_eq!(columns(1, 1140.0), (1, WIDEST));
        assert_eq!(columns(9, 794.0).0, 3);
        assert!(fits(12) && !fits(13) && !fits(0));
    }
}
