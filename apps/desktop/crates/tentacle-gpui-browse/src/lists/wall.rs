//! LES GRANDES AFFICHES de Mes favoris : peu de titres, montrés en grand, posés à des hauteurs différentes
//! comme sur un mur. Au-delà de douze, ou regroupés, la grille ordinaire.
use gpui::{AnyElement, Context, Div, Entity, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::cards::{CardSize, TitleCard, density};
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

/// Les colonnes du mur et leur largeur, dans une page large de `width`, à cette taille de cartes. PUR.
fn columns(size: CardSize, count: usize, width: f32) -> (usize, f32) {
    let most = (((width + GAP) / (LEAST + GAP)) as usize).max(1);
    // À l'aise, quatre par ligne ; une fenêtre très large en prend une de plus.
    let normal = most.min(if width > 1500.0 { 5 } else { 4 });
    let columns = size.columns(normal).min(count);
    (
        columns,
        ((width - GAP * (columns - 1) as f32) / columns as f32).min(size.scaled(WIDEST)),
    )
}

impl ListPage {
    pub(super) fn wall(&self, cards: &[Entity<TitleCard>], width: f32, cx: &mut Context<Self>) -> Div {
        let (columns, card_width) = columns(density::current(), cards.len(), width);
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
        let of = |count, width| columns(CardSize::Medium, count, width);
        let (count, width) = of(4, 1140.0);
        assert_eq!(count, 4);
        assert!((width - 274.5).abs() < 0.1);
        assert_eq!(of(1, 1140.0), (1, WIDEST));
        assert_eq!(of(9, 794.0).0, 3);
        assert!(fits(12) && !fits(13) && !fits(0));
    }

    #[test]
    fn the_three_sizes_differ_for_any_number_of_favorites() {
        for count in 1..=MOST {
            for width in [652.0, 1140.0, 1620.0, 3500.0] {
                let [small, medium, large] =
                    [CardSize::Small, CardSize::Medium, CardSize::Large].map(|size| columns(size, count, width).1);
                assert!(
                    small < medium && medium < large,
                    "{count} à {width} : {small}, {medium}, {large}"
                );
            }
        }
    }
}
