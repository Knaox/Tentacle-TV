//! LES ÉPISODES D'UNE SAISON, rangés par TRANCHES : trois cents images ne se montent pas d'un coup, ni ne se parcourent. Une
//! seule tranche : pas de choix à montrer. Une fin de moins de cinq rejoint la précédente.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::view_images::FicheCard;

const RANGE: usize = 20;
const SHORTEST: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EpisodeRange {
    pub key: String,
    /// Les épisodes de `start` compris à `end` exclu.
    pub start: usize,
    pub end: usize,
    /// Les numéros de son premier et de son dernier : « 21 à 40 ».
    #[ts(type = "number")]
    pub from: i64,
    #[ts(type = "number")]
    pub to: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeasonView {
    pub cards: Vec<FicheCard>,
    pub ranges: Vec<EpisodeRange>,
    /// La tranche où s'ouvrir quand rien n'est à reprendre : celle du premier épisode pas encore vu, sinon la première.
    pub open: String,
}

fn bounds(count: usize) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = (0..count)
        .step_by(RANGE)
        .map(|start| (start, count.min(start + RANGE)))
        .collect();
    if ranges.len() > 1 && ranges.last().is_some_and(|(start, end)| end - start < SHORTEST) {
        ranges.pop();
        if let Some(last) = ranges.last_mut() {
            last.1 = count;
        }
    }
    ranges
}

/// PUR.
pub fn season_view(cards: Vec<FicheCard>) -> SeasonView {
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    let number = |at: usize| cards[at].index_number.map_or(at as i64 + 1, |number| number as i64);
    let ranges: Vec<EpisodeRange> = bounds(cards.len())
        .into_iter()
        .map(|(start, end)| EpisodeRange {
            key: start.to_string(),
            start,
            end,
            from: number(start),
            to: number(end - 1),
        })
        .collect();
    let unseen = cards.iter().position(|card| !card.watched).unwrap_or(0);
    let open = (ranges.iter()).find(|range| (range.start..range.end).contains(&unseen));
    SeasonView {
        open: open.map_or_else(|| "0".to_owned(), |range| range.key.clone()),
        ranges,
        cards,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn season(count: usize, seen: usize) -> Vec<FicheCard> {
        (0..count)
            .map(|n| {
                serde_json::from_value(
                    json!({ "id": format!("e{n}"), "kind": "Episode", "name": "", "wide": true,
                    "progressPercent": 0.0, "watched": n < seen, "selected": false, "indexNumber": n + 101 }),
                )
                .expect("un épisode")
            })
            .collect()
    }

    #[test]
    fn a_long_season_is_cut_in_twenties_and_a_short_tail_joins_the_one_before() {
        assert_eq!(bounds(0), []);
        assert_eq!(bounds(20), [(0, 20)]);
        assert_eq!(bounds(24), [(0, 24)]);
        assert_eq!(bounds(25), [(0, 20), (20, 25)]);
        assert_eq!(bounds(64), [(0, 20), (20, 40), (40, 64)]);
    }

    #[test]
    fn a_season_opens_on_its_first_unseen_episode() {
        let view = season_view(season(64, 45));
        assert_eq!((view.open.as_str(), view.ranges.len()), ("40", 3));
        assert_eq!((view.ranges[1].from, view.ranges[1].to), (121, 140));
        // Tout vu, ou vide : du début.
        assert_eq!(season_view(season(64, 64)).open, "0");
        assert_eq!(season_view(Vec::new()).open, "0");
    }
}
