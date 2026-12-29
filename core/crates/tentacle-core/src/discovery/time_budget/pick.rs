//! CE QUI TIENT DANS LA SOIRÉE : d'une carte à un titre et son temps — un film entier, ce qui RESTE d'un
//! film ou d'un épisode commencé, l'épisode suivant d'une série. Toutes les règles sont PURES.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::library::remote::card_model::CardModel;
use crate::text::measure::{DurationStyle, duration_text};

const TICKS_PER_MINUTE: i64 = 60 * 10_000_000;

/// D'où vient un titre, du plus attendu au moins : quand la place manque, les derniers cèdent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "TimeBudgetSource")]
pub enum Source {
    /// Commencé : il reste à le finir.
    Resume,
    /// L'épisode suivant.
    NextUp,
    /// Une recommandation de la page.
    Reco,
    /// Ma liste.
    Watchlist,
    /// Le reste de la bibliothèque, quand le reste ne suffit pas.
    Library,
}

/// Un titre proposé, et le temps qu'il prend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "TimeBudgetPick")]
pub struct Pick {
    pub id: String,
    /// Le film, ou la série d'un épisode.
    pub name: String,
    /// La saison et le numéro d'un épisode ; `null` : un film, ou un épisode sans numéro.
    #[ts(type = "[number, number] | null")]
    pub episode: Option<(i64, i64)>,
    pub poster: Option<String>,
    #[ts(type = "number")]
    pub minutes: i64,
    /// Le même, écrit : « 1 h 40 ».
    pub text: String,
    /// Ce temps est ce qui RESTE d'un titre commencé.
    pub started: bool,
    pub source: Source,
}

/// « 1 h 40 », « 2 h 00 ». PUR.
pub fn minutes_text(minutes: i64) -> String {
    duration_text(minutes as f64 * 60_000.0, "fr", DurationStyle::LengthPadded).unwrap_or_default()
}

/// L'affiche : celle de la SÉRIE pour un épisode, dont l'image à lui est une vue en large. PUR.
fn poster_of(card: &CardModel) -> Option<String> {
    let url = card.poster_url.clone()?;
    let (item, series) = (&card.item.id, card.item.series_id.as_ref());
    match series.filter(|_| card.item.r#type == "Episode" && url.contains("/Images/Primary")) {
        Some(series) => Some(untagged(&url.replace(item.as_str(), series))),
        None => Some(url),
    }
}

/// L'adresse sans l'empreinte de l'image d'un autre titre.
fn untagged(url: &str) -> String {
    let Some((path, query)) = url.split_once('?') else {
        return url.to_owned();
    };
    let kept: Vec<&str> = query.split('&').filter(|part| !part.starts_with("tag=")).collect();
    format!("{path}?{}", kept.join("&"))
}

/// Le titre d'une carte et son temps ; `None` : une série entière, un titre déjà vu, une durée inconnue.
pub fn pick_of(card: &CardModel, source: Source) -> Option<Pick> {
    let item = &card.item;
    if !matches!(item.r#type.as_str(), "Movie" | "Episode") {
        return None;
    }
    let seen = item.user_data.as_ref();
    let total = item.run_time_ticks.filter(|ticks| *ticks > 0)?;
    let at = seen
        .and_then(|data| data.playback_position_ticks)
        .filter(|at| *at > 0 && *at < total);
    if at.is_none() && seen.is_some_and(|data| data.played == Some(true)) {
        return None;
    }
    let minutes = ((total - at.unwrap_or(0) + TICKS_PER_MINUTE / 2) / TICKS_PER_MINUTE).max(1);
    let series = item.series_name.clone().filter(|_| item.r#type == "Episode");
    let episode = match (item.r#type.as_str(), item.parent_index_number, item.index_number) {
        ("Episode", Some(season), Some(episode)) => Some((season.into(), episode.into())),
        _ => None,
    };
    Some(Pick {
        id: item.id.clone(),
        name: series.unwrap_or_else(|| item.name.clone()),
        episode,
        poster: poster_of(card),
        minutes,
        text: minutes_text(minutes),
        started: at.is_some(),
        source,
    })
}

/// Du plus court au plus long ; à temps égal, le plus attendu, puis le nom.
fn order(pick: &Pick) -> (i64, Source, &str, Option<(i64, i64)>) {
    (pick.minutes, pick.source, &pick.name, pick.episode)
}

/// Les titres à montrer : un seul par identifiant (le plus attendu l'emporte), `most` au plus, du plus court au
/// plus long.
pub fn arranged(mut picks: Vec<Pick>, most: usize) -> Vec<Pick> {
    picks.sort_by_key(|pick| pick.source);
    let mut kept: Vec<Pick> = Vec::with_capacity(most.min(picks.len()));
    for pick in picks {
        if kept.len() < most && !kept.iter().any(|known| known.id == pick.id) {
            kept.push(pick);
        }
    }
    kept.sort_by(|a, b| order(a).cmp(&order(b)));
    kept
}

/// Un film fleuve.
const LONG: i64 = 150;
/// Les films fleuves ajoutés au plus.
const LONG_MOST: usize = 18;

/// Les plus longs films s'ajoutent à la suite, sans rien chasser.
pub fn with_long(mut picks: Vec<Pick>, long: Vec<Pick>) -> Vec<Pick> {
    let mut left = LONG_MOST;
    for pick in long.into_iter().filter(|pick| pick.minutes >= LONG) {
        if left > 0 && !picks.iter().any(|known| known.id == pick.id) {
            picks.push(pick);
            left -= 1;
        }
    }
    picks.sort_by(|a, b| order(a).cmp(&order(b)));
    picks
}

/// Combien tiennent dans ce temps.
pub fn fitting(picks: &[Pick], minutes: i64) -> usize {
    picks.iter().filter(|pick| pick.minutes <= minutes).count()
}

/// L'heure où un titre de `minutes` finit, l'horloge de l'appareil étant à `now` minutes depuis minuit.
pub fn ends(now: i64, minutes: i64) -> (i64, i64) {
    let at = (now + minutes).rem_euclid(24 * 60);
    (at / 60, at % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_poster_of_a_series_does_not_carry_the_mark_of_the_episode() {
        let url = untagged("http://x/Items/s/Images/Primary?maxHeight=450&tag=abc&quality=90");
        assert_eq!(url, "http://x/Items/s/Images/Primary?maxHeight=450&quality=90");
    }

    fn pick(id: &str, minutes: i64, source: Source) -> Pick {
        Pick {
            id: id.into(),
            name: id.into(),
            episode: None,
            poster: None,
            minutes,
            text: minutes_text(minutes),
            started: false,
            source,
        }
    }

    #[test]
    fn what_was_started_wins_over_the_same_title_elsewhere_and_the_shortest_comes_first() {
        let picks = arranged(
            vec![
                pick("a", 120, Source::Library),
                pick("b", 90, Source::Reco),
                pick("a", 12, Source::Resume),
                pick("c", 24, Source::NextUp),
            ],
            10,
        );
        let ids: Vec<_> = picks.iter().map(|pick| (pick.id.as_str(), pick.minutes)).collect();
        assert_eq!(ids, [("a", 12), ("c", 24), ("b", 90)]);
        assert_eq!(fitting(&picks, 24), 2);
        assert_eq!(fitting(&picks, 11), 0);
    }

    #[test]
    fn a_crowded_page_keeps_the_most_expected_ones() {
        let mut picks: Vec<Pick> = (0..50).map(|n| pick(&format!("l{n}"), 90, Source::Library)).collect();
        picks.push(pick("reprise", 200, Source::Resume));
        let kept = arranged(picks, 8);
        assert_eq!(kept.len(), 8);
        assert!(kept.iter().any(|pick| pick.id == "reprise"));
    }

    #[test]
    fn the_longest_films_join_the_others_whatever_their_number() {
        let crowd: Vec<Pick> = (0..40)
            .map(|n| pick(&format!("e{n}"), 20 + n, Source::NextUp))
            .collect();
        let long = vec![
            pick("fleuve", 270, Source::Library),
            pick("e3", 23, Source::Library),
            pick("court", 95, Source::Library),
        ];
        let kept = with_long(arranged(crowd, 36), long);
        assert_eq!(kept.len(), 37);
        assert_eq!(kept.last().map(|pick| pick.id.as_str()), Some("fleuve"));
    }

    #[test]
    fn the_clock_passes_midnight() {
        assert_eq!(ends(17 * 60 + 10, 100), (18, 50));
        assert_eq!(ends(23 * 60 + 30, 45), (0, 15));
    }
}
