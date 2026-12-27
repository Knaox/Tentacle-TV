//! « COMBIEN DE TEMPS AVEZ-VOUS ? » : on règle le temps de sa soirée, et seuls les titres qui tiennent dedans
//! restent allumés — un film entier, ce qui reste d'un film commencé, l'épisode suivant d'une série.
//!
//! Tout se tire de la bibliothèque et du compte : les reprises et les épisodes suivants, les
//! recommandations de la page, Ma liste ; et, s'il n'y a pas là de quoi choisir, les films non vus les mieux
//! notés. Au bout de la glissière (« 3 h 50 et plus », `scale`), tout tient : les plus longs films pas encore
//! vus s'y ajoutent. Rien n'est envoyé, le temps choisi reste sur l'appareil : la même chose avec un serveur
//! Tentacle et en direct.
//!
//! `picks` compose, à partir de cartes déjà lues : c'est LA règle, une fois. Le bureau lui donne celles qu'il
//! tient déjà (le cache de son accueil) ; la porte (`door`) les lit elle-même.
pub mod door;
pub mod pick;
mod read;
pub mod scale;

use pick::{Pick, Source, arranged, pick_of, with_long};

use crate::library::remote::card_model::CardModel;

/// Le temps choisi, en minutes, gardé sur l'appareil.
pub const TIME_BUDGET_STORAGE_KEY: &str = "tentacle_reco_time_budget";
/// Une heure quarante : un film ordinaire.
pub const USUAL: f32 = 100.0;
/// En deçà, la bibliothèque complète.
pub const ENOUGH: usize = 14;
/// À partir de là, les plus longs films se demandent.
pub const NEAR_THE_END: f32 = 165.0;
/// Les titres montrés au plus.
pub const MOST: usize = 36;

/// Les cartes d'où viennent les titres, chacune dans sa rangée.
#[derive(Clone, Copy, Debug, Default)]
pub struct TimeBudgetCards<'a> {
    pub resume: &'a [CardModel],
    pub next_up: &'a [CardModel],
    pub watchlist: &'a [CardModel],
    /// Les films de la bibliothèque : demandés seulement si le reste ne suffit pas (`ENOUGH`).
    pub library: &'a [CardModel],
    /// Les plus longs films, demandés quand la main approche du bout (`NEAR_THE_END`).
    pub long: &'a [CardModel],
}

/// Les titres d'une rangée.
pub fn picks_of(cards: &[CardModel], source: Source) -> Vec<Pick> {
    cards.iter().filter_map(|card| pick_of(card, source)).collect()
}

/// Ce qui se montre. `suggested` : les titres des rangées de « Pour vous ».
pub fn picks(cards: TimeBudgetCards<'_>, suggested: &[Pick]) -> Vec<Pick> {
    let mut picks = picks_of(cards.resume, Source::Resume);
    picks.extend(picks_of(cards.next_up, Source::NextUp));
    picks.extend(suggested.iter().cloned());
    picks.extend(picks_of(cards.watchlist, Source::Watchlist));
    picks.extend(picks_of(cards.library, Source::Library));
    // Un film fleuve n'est jamais de ceux qui cèdent la place : au bout de la glissière, il est là.
    let mut long = picks.clone();
    long.extend(picks_of(cards.long, Source::Library));
    with_long(arranged(picks, MOST), long)
}

/// Le temps gardé sur l'appareil, ramené sur un cran.
pub fn kept_minutes(raw: Option<&str>) -> i64 {
    let kept = raw.and_then(|kept| kept.parse::<f32>().ok()).unwrap_or(USUAL);
    scale::minutes_at(scale::stop_of(kept))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_kept_before_comes_back_on_a_stop() {
        assert_eq!(kept_minutes(None), 100);
        assert_eq!(kept_minutes(Some("45")), 45);
        assert_eq!(kept_minutes(Some("300")), scale::TOP);
        assert_eq!(kept_minutes(Some("n'importe quoi")), 100);
    }
}
