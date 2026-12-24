//! « RECOMMANDÉS POUR VOUS » dans Ma liste : combien chaque titre correspond aux goûts du compte (« 94 % »), sur
//! l'échelle de la page « Pour vous ». Le serveur seul le sait : la page lui donne sa liste, et n'offre ce tri que s'il
//! répond. Le moteur de la liste n'en sait rien (`sort::wire`) : l'ordre se fait ici.
use std::collections::HashMap;

use gpui::{Context, Task};
use tentacle_client::{
    CardModel, DiscoveryAnswer, DiscoveryIntent, DiscoveryRecoAnswer, DiscoveryRecoIntent, UserList, UserListPage,
};
use tentacle_gpui_kit::cards::shared::feature_available;
use tentacle_gpui_kit::{engine, i18n};

use super::ListPage;
use crate::library::sort::{LIST_SORTS, MATCHED_SORTS, by_match};

/// La capacité, côté moteur.
const FEATURE: &str = "discovery.titleMatches";

/// Ce que le serveur a dit de cette liste.
#[derive(Default)]
pub(super) struct Matches {
    /// Par titre de la liste (`list_target_id`).
    known: HashMap<String, f64>,
    /// La liste demandée la dernière.
    asked: Vec<String>,
    task: Option<Task<()>>,
}

/// L'ordre du tri : le plus proche de ses goûts d'abord (ou l'inverse) ; un titre sans note, toujours après. PUR.
fn order(notes: &[Option<f64>], descending: bool) -> Vec<usize> {
    let mut ranks: Vec<usize> = (0..notes.len()).collect();
    ranks.sort_by(|a, b| match (notes[*a], notes[*b]) {
        (Some(a), Some(b)) if descending => b.total_cmp(&a),
        (Some(a), Some(b)) => a.total_cmp(&b),
        (a, b) => b.is_some().cmp(&a.is_some()),
    });
    ranks
}

fn reordered<T: Clone>(all: &[T], ranks: &[usize]) -> Vec<T> {
    ranks.iter().filter_map(|rank| all.get(*rank).cloned()).collect()
}

/// « 94 % pour vous ».
pub(super) fn words(percent: f64) -> String {
    i18n::tr_with("reco:spotlightMatch", &[("match", format!("{percent:.0}"))])
}

impl ListPage {
    /// La note de ce titre, quand la page est rangée par elles.
    pub(super) fn match_of(&self, card: &CardModel) -> Option<f64> {
        let known = by_match(&self.query.state).then(|| self.matches.known.get(&card.list_target_id));
        known.flatten().copied()
    }

    /// La liste dans l'ordre choisi.
    pub(super) fn arranged(&self, mut found: UserListPage) -> UserListPage {
        if !by_match(&self.query.state) {
            return found;
        }
        let notes: Vec<Option<f64>> = found.cards.iter().map(|card| self.match_of(card)).collect();
        let ranks = order(&notes, self.query.state.sort_order != "Ascending");
        found.cards = reordered(&found.cards, &ranks);
        found.rows = reordered(&found.rows, &ranks);
        found
    }

    /// La liste a changé : ses notes se demandent, une fois par contenu.
    pub(super) fn ask_matches(&mut self, cx: &mut Context<Self>) {
        if self.list != UserList::Watchlist || !feature_available(cx, FEATURE) {
            return;
        }
        let Some(found) = self.found.get() else { return };
        let mut titles: Vec<String> = found.cards.iter().map(|card| card.list_target_id.clone()).collect();
        titles.sort_unstable();
        // Un filtre ne fait que retirer des titres déjà notés.
        let known = titles
            .iter()
            .all(|title| self.matches.asked.binary_search(title).is_ok());
        if titles.is_empty() || known {
            return;
        }
        self.matches.asked.clone_from(&titles);
        let client = engine::client(cx);
        self.matches.task = Some(cx.spawn(async move |page, cx| {
            let intent = DiscoveryIntent::Reco(DiscoveryRecoIntent::RecoTitles { titles });
            let Ok(DiscoveryAnswer::Reco(DiscoveryRecoAnswer::RecoTitles(told))) = client.ask(intent).await else {
                return;
            };
            let _ = page.update(cx, |page, cx| {
                let notes = told.titles.into_iter();
                let notes = notes.filter_map(|title| Some((title.title, title.match_percent?)));
                page.matches.known.extend(notes);
                let offered = told.available && !page.matches.known.is_empty();
                let sorts: &'static [_] = if offered { &MATCHED_SORTS } else { &LIST_SORTS };
                page.bar.update(cx, |bar, cx| bar.set_sorts(sorts, cx));
                cx.notify();
            });
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::order;

    #[test]
    fn the_closest_to_your_taste_comes_first_and_the_unknown_last() {
        let notes = [Some(40.0), None, Some(94.0), Some(71.0), None];
        assert_eq!(order(&notes, true), [2, 3, 0, 1, 4]);
        assert_eq!(
            order(&notes, false),
            [0, 3, 2, 1, 4],
            "à l'envers, l'inconnu reste après"
        );
    }
}
