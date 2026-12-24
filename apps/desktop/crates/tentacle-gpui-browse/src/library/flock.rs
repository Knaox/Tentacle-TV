//! LA GRILLE CHANGE D'ORDRE (un tri, un filtre, des couleurs enfin lues, un titre retiré) : tout est à sa place tout de
//! suite, et seules les affiches qui ont changé de place paraissent en un fondu bref. Rien ne vole : on trie pour
//! trouver un film, pas pour regarder la grille se ranger.
use std::ops::Range;
use std::rc::Rc;

use gpui::{App, Div, Entity, EntityId, Window};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::motion::mover::{self, Go, Pose};
use tentacle_gpui_kit::motion::spring::SHEET;

use super::grid::{self, Over};

/// Les rangs de `within` où une autre affiche a pris la place. PUR.
fn changed(before: &[EntityId], after: &[EntityId], within: Range<usize>) -> Vec<usize> {
    let within = within.start.min(after.len())..within.end.min(after.len());
    within.filter(|at| before.get(*at) != Some(&after[*at])).collect()
}

pub struct Flock {
    /// Ce qui distingue ses affiches de celles d'une autre grille.
    salt: u64,
    order: Vec<EntityId>,
    columns: usize,
    /// La grille a fait attendre : ses premières affiches paraissent en fondu.
    waited: bool,
}

impl Flock {
    pub fn new(owner: EntityId) -> Self {
        Self {
            salt: mover::key(("flock", owner)),
            order: Vec::new(),
            columns: 0,
            waited: false,
        }
    }

    /// Des places vides sont à l'écran, en attendant les affiches.
    pub fn waits(&mut self) {
        self.waited = true;
        self.order.clear();
    }

    /// La grille, à l'ordre neuf. À appeler au rendu.
    pub fn grid(
        &mut self,
        cards: &[Entity<TitleCard>],
        (columns, stride): (usize, f32),
        rows: Range<usize>,
        over: &Over,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        self.settle(cards, columns, &rows, window, cx);
        let salt = self.salt;
        let key: grid::Keyed = Rc::new(move |card| mover::key((salt, card)));
        grid::poster_grid(cards, columns, stride, rows, over, Some(&key))
    }

    fn settle(
        &mut self,
        cards: &[Entity<TitleCard>],
        columns: usize,
        rows: &Range<usize>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let same_order =
            self.order.len() == cards.len() && self.order.iter().zip(cards).all(|(id, card)| *id == card.entity_id());
        let same_columns = std::mem::replace(&mut self.columns, columns) == columns;
        if same_order {
            return;
        }
        let order: Vec<EntityId> = cards.iter().map(Entity::entity_id).collect();
        let before = std::mem::replace(&mut self.order, order);
        let waited = std::mem::take(&mut self.waited);
        // La première grille, et une fenêtre qu'on étire, se posent sans rien.
        if (before.is_empty() && !waited) || !same_columns {
            return;
        }
        for at in changed(&before, &self.order, rows.start * columns..rows.end * columns) {
            let key = mover::key((self.salt, self.order[at]));
            mover::leave_from(key, Pose::born(1.0), Go::with(SHEET), window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_places_that_change_hands_are_shown_again() {
        let ids = |of: &[u64]| -> Vec<EntityId> { of.iter().map(|id| EntityId::from(*id)).collect() };
        let before = ids(&[1, 2, 3, 4]);
        assert_eq!(changed(&before, &ids(&[1, 3, 2, 4]), 0..8), [1, 2]);
        assert!(changed(&before, &before, 0..4).is_empty());
        // La suite d'une bibliothèque arrive : ce qu'on regardait ne bouge pas ; hors de l'écran, rien.
        assert_eq!(changed(&before, &ids(&[1, 2, 3, 4, 5]), 0..8), [4]);
        assert!(changed(&before, &ids(&[4, 3, 2, 1]), 8..12).is_empty());
    }
}
