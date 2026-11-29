//! LA FEUILLE DES SAISONS à demander d'une série — le modèle UNIQUE
//! (`packages/shared/src/search/seasonPick.ts`) : une ligne par saison, dans
//! l'ordre que donne l'extension (`titles.seasons`).
//!
//! Ce qui se demande, et où en sont les autres saisons, c'est l'extension qui
//! le dit, avec ses mots (« Demandée »). L'app n'y ajoute qu'UNE chose, qu'elle
//! sait mieux qu'elle : les saisons que SA bibliothèque a déjà — « Dans la
//! bibliothèque », jamais à cocher, même quand l'extension n'en sait encore
//! rien. On ne demande pas ce qu'on a. Trois saisons numérotées ou plus qu'on
//! a tiennent en UNE ligne (« Saisons 1–15 », `season_runs`).
//!
//! Les mots de l'app ne sont pas écrits ici : chaque texte est une CLÉ de
//! l'espace `requests` et ses valeurs, que l'écran traduit.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::text::{ExtBadge, ExtTone};
use super::title_seasons::{TitleSeason, TitleSeasonsAnswer};
use super::titles_mine::season_runs;

/// Au-delà, les saisons numérotées qu'on a tiennent en une ligne.
const GROUP_FROM: usize = 3;

/// Le ton d'une saison qui ne se coche pas : là, demandée, sinon neutre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtSeasonPickTone")]
pub enum SeasonPickTone {
    Ready,
    Pending,
    Neutral,
}

/// Le nom d'une ligne.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "ExtSeasonPickLabel")]
pub enum SeasonPickLabel {
    /// Le nom que l'extension donne (« Saison 1 », « Épisodes spéciaux »).
    Name { text: String },
    /// `requests:seasonFallback` (« Saison {{number}} »).
    Number { number: i64 },
    /// `requests:seasons` (« Saisons {{list}} ») : les morceaux de `season_runs`, à joindre par
    /// des virgules puis `requests:and` ; `count` : le nombre de saisons (le pluriel).
    Group { count: usize, parts: Vec<String> },
}

/// Où en est une saison qui ne se coche pas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "ExtSeasonPickStatus")]
pub enum SeasonPickStatus {
    /// `requests:seasonInLibrary`.
    InLibrary,
    /// Les mots de l'extension (vides si elle n'en a pas).
    Stated { label: String, tone: SeasonPickTone },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSeasonPickRow")]
pub struct SeasonPickRow {
    pub number: i64,
    pub label: SeasonPickLabel,
    /// `requests:seasonEpisodes` (« {{count}} épisodes ») ; `null` : l'extension ne le dit pas.
    pub episodes: Option<f64>,
    /// Pas à cocher : où elle en est.
    pub status: Option<SeasonPickStatus>,
    pub selected: bool,
}

/// Ce que la feuille dit à la place d'une liste à cocher (clés de l'espace `requests`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSeasonPickMessage")]
pub enum SeasonPickMessage {
    /// `requests:seasonsFailed`.
    Failed,
    /// `requests:seasonsLoading`.
    Loading,
    /// `requests:seasonsNone`.
    Nothing,
}

impl SeasonPickMessage {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Failed => "requests:seasonsFailed",
            Self::Loading => "requests:seasonsLoading",
            Self::Nothing => "requests:seasonsNone",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSeasonPick")]
pub struct SeasonPick {
    /// `null` : elles se lisent encore.
    pub rows: Option<Vec<SeasonPickRow>>,
    pub message: Option<SeasonPickMessage>,
    /// Les saisons qui se cochent, dans leur ordre.
    pub requestable: Vec<i64>,
    /// Les saisons cochées qui partiront, dans leur ordre (`requests:seasonsSubmit` dit leur nombre).
    pub chosen: Vec<i64>,
}

fn tone_of(badge: Option<&ExtBadge>) -> SeasonPickTone {
    match badge.map(|badge| badge.tone) {
        Some(ExtTone::Success) => SeasonPickTone::Ready,
        Some(ExtTone::Info) => SeasonPickTone::Pending,
        _ => SeasonPickTone::Neutral,
    }
}

/// Une saison se coche si l'extension l'offre ET que la bibliothèque ne l'a pas.
fn is_requestable(season: &TitleSeason, library: &[i64]) -> bool {
    season.requestable && !library.contains(&season.number)
}

/// Les saisons qui se cochent, dans leur ordre.
pub fn requestable_season_numbers(answer: Option<&TitleSeasonsAnswer>, library: &[i64]) -> Vec<i64> {
    answer
        .map(|answer| {
            answer
                .seasons
                .iter()
                .filter(|season| is_requestable(season, library))
                .map(|season| season.number)
                .collect()
        })
        .unwrap_or_default()
}

fn row_of(season: &TitleSeason, checked: &[i64], library: &[i64]) -> SeasonPickRow {
    let label = match &season.name {
        Some(name) => SeasonPickLabel::Name { text: name.clone() },
        None => SeasonPickLabel::Number { number: season.number },
    };
    let (status, selected) = if library.contains(&season.number) {
        (Some(SeasonPickStatus::InLibrary), false)
    } else if !season.requestable {
        let stated = SeasonPickStatus::Stated {
            label: season
                .badge
                .as_ref()
                .map(|badge| badge.label.clone())
                .unwrap_or_default(),
            tone: tone_of(season.badge.as_ref()),
        };
        (Some(stated), false)
    } else {
        (None, checked.contains(&season.number))
    };
    SeasonPickRow {
        number: season.number,
        label,
        episodes: season.episode_count,
        status,
        selected,
    }
}

/// Les lignes, dans l'ordre de l'extension ; les saisons numérotées qu'on a, regroupées à la première.
fn rows_of(seasons: &[TitleSeason], checked: &[i64], library: &[i64]) -> Vec<SeasonPickRow> {
    let owned: Vec<i64> = seasons
        .iter()
        .filter(|season| season.number > 0 && library.contains(&season.number))
        .map(|season| season.number)
        .collect();
    let grouped = owned.len() >= GROUP_FROM;
    let mut rows = Vec::new();
    for season in seasons {
        if grouped && owned.contains(&season.number) {
            if Some(&season.number) == owned.first() {
                rows.push(SeasonPickRow {
                    number: season.number,
                    label: SeasonPickLabel::Group {
                        count: owned.len(),
                        parts: season_runs(&owned),
                    },
                    episodes: None,
                    status: Some(SeasonPickStatus::InLibrary),
                    selected: false,
                });
            }
            continue;
        }
        rows.push(row_of(season, checked, library));
    }
    rows
}

/// La feuille : `answer` `None` tant que les saisons se lisent ; `library` : les numéros que la
/// bibliothèque a (vide : elle n'a rien, ou le titre n'y est pas).
pub fn season_pick(answer: Option<&TitleSeasonsAnswer>, failed: bool, checked: &[i64], library: &[i64]) -> SeasonPick {
    let requestable = requestable_season_numbers(answer, library);
    let message = if failed || answer.is_some_and(|answer| answer.failure.is_some()) {
        Some(SeasonPickMessage::Failed)
    } else if answer.is_none() {
        Some(SeasonPickMessage::Loading)
    } else if requestable.is_empty() {
        Some(SeasonPickMessage::Nothing)
    } else {
        None
    };
    SeasonPick {
        rows: answer.map(|answer| rows_of(&answer.seasons, checked, library)),
        message,
        chosen: requestable
            .iter()
            .copied()
            .filter(|number| checked.contains(number))
            .collect(),
        requestable,
    }
}
