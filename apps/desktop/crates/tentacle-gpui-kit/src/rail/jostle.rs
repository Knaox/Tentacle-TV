//! UNE CARTE S'OUVRE, ses voisines s'écartent AVEC UN RESSORT : la rangée leur donne leur place (`spacing.rs`), et
//! chacune la dépasse un peu avant de s'y poser, de moins en moins loin d'elle. Refermée, l'élan va dans l'autre sens.
//! Seul ce qu'on voit bouge (`motion::mover`) : la rangée ne se redessine pas.
use gpui::{Context, Entity, EntityId, Window};

use super::Rail;
use crate::cards::TitleCard;
use crate::motion::mover::{self, Go, Pose};
use crate::motion::spring::JOSTLE;

/// L'élan de la première voisine, en points par seconde, et ce qu'il en reste à chaque rang.
const PUSH: f32 = 260.0;
const FADES: f32 = 0.62;
/// Au-delà, plus personne ne le sent.
const REACH: usize = 6;

/// La clé d'une carte dans sa rangée.
pub(super) fn key(card: EntityId) -> u64 {
    mover::key(("rail.jostle", card))
}

/// L'élan de la carte `rank` quand s'ouvre celle du rang `open` : elle s'éloigne d'elle. PUR.
fn push(rank: usize, open: usize) -> f32 {
    let far = rank.abs_diff(open);
    if far == 0 || far > REACH {
        return 0.0;
    }
    let away = if rank > open { 1.0 } else { -1.0 };
    away * PUSH * FADES.powi(far as i32 - 1)
}

impl Rail {
    /// Une autre carte est ouverte qu'au dernier rendu : ses voisines le sentent.
    pub(super) fn jostle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_open = |card: &&Entity<TitleCard>| card.read(cx).is_open();
        let now = self.cards.iter().find(is_open).map(Entity::entity_id);
        let before = std::mem::replace(&mut self.opened, now);
        if before == now {
            return;
        }
        let rank = |id: Option<EntityId>| id.and_then(|id| self.cards.iter().position(|card| card.entity_id() == id));
        let (Some((open, way)), false) = (
            rank(now)
                .map(|at| (at, 1.0))
                .or_else(|| rank(before).map(|at| (at, -0.6))),
            cx.reduce_motion(),
        ) else {
            return;
        };
        for (at, card) in self.cards.iter().enumerate() {
            let push = push(at, open) * way;
            if push != 0.0 {
                let how = Go::with(JOSTLE).pushed(push);
                mover::go(key(card.entity_id()), Pose::REST, how, window, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_move_away_less_and_less() {
        assert_eq!((push(3, 3), push(4, 3), push(2, 3)), (0.0, PUSH, -PUSH));
        assert!(push(5, 3) < push(4, 3) && push(9, 3) > 0.0);
        assert_eq!(push(10, 3), 0.0);
    }
}
