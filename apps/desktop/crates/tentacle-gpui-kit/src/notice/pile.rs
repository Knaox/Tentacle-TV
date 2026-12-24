//! LA PILE, en règles PURES : lesquels montrer, dans quel ordre.
use std::cmp::Reverse;

use super::Notice;

/// Pas plus de trois à la fois : au-delà, on ne lit plus rien. Les autres attendent leur place.
pub(super) const MOST: usize = 3;

/// Un avis et son rang d'arrivée.
pub(super) struct Arrived {
    pub notice: Notice,
    pub order: u64,
}

/// Les avis à montrer, du haut au bas : sans doublon, le plus grave d'abord, puis le plus récent.
pub(super) fn choose(mut all: Vec<Arrived>) -> Vec<Arrived> {
    all.sort_by_key(|one| Reverse((one.notice.weight, one.order)));
    let mut kept: Vec<Arrived> = Vec::new();
    for one in all {
        let known = |other: &Arrived| other.notice.key == one.notice.key || other.notice.same_words(&one.notice);
        if kept.len() < MOST && !kept.iter().any(known) {
            kept.push(one);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Icon;
    use crate::notice::Weight;

    fn said(key: &'static str, weight: Weight, order: u64) -> Arrived {
        Arrived {
            notice: Notice::new(key, weight, Icon::Info).title(key),
            order,
        }
    }

    fn keys(chosen: &[Arrived]) -> Vec<&str> {
        chosen.iter().map(|one| one.notice.key.as_ref()).collect()
    }

    #[test]
    fn the_gravest_first_then_the_latest_and_three_at_most() {
        let chosen = choose(vec![
            said("enregistré", Weight::Brief, 1),
            said("panne", Weight::Blocking, 2),
            said("message", Weight::Info, 3),
            said("autre message", Weight::Info, 4),
        ]);
        assert_eq!(keys(&chosen), ["panne", "autre message", "message"]);
    }

    #[test]
    fn two_notices_that_say_the_same_are_one() {
        let twin = Arrived {
            notice: Notice::new("b", Weight::Failed, Icon::Info).title("a"),
            order: 2,
        };
        assert_eq!(keys(&choose(vec![said("a", Weight::Failed, 1), twin])), ["b"]);
        let again = vec![said("a", Weight::Info, 1), said("a", Weight::Info, 2)];
        assert_eq!(choose(again).len(), 1);
    }
}
