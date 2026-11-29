//! Les RANGÉES d'une collection — une bibliothèque, Ma liste, Mes favoris —
//! rangées par genre, par décennie, par lettres, par note, ou par type pour
//! une liste. Portage à l'identique de `packages/tv-core/src/groups/groupModel.ts`.
//!
//! Ce module dit les modes et le titre d'un groupe ; les règles sont dans
//! `list_groups` (une liste, toute en mémoire) et `library_groups` (une
//! bibliothèque, groupe par groupe).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::ascii_base::ascii_base;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum GroupMode {
    Genre,
    Year,
    Alpha,
    Rating,
    Type,
}

/// Une bibliothèque : le catalogue est sur le serveur, chaque rangée est une requête.
pub const LIBRARY_GROUP_MODES: [GroupMode; 4] =
    [GroupMode::Genre, GroupMode::Year, GroupMode::Alpha, GroupMode::Rating];
/// Ma liste, Mes favoris : toute la liste est en mémoire.
pub const LIST_GROUP_MODES: [GroupMode; 3] = [GroupMode::Type, GroupMode::Genre, GroupMode::Alpha];
pub const DEFAULT_LIBRARY_GROUP: GroupMode = GroupMode::Genre;
pub const DEFAULT_LIST_GROUP: GroupMode = GroupMode::Type;

/// Le type d'une rangée d'une liste rangée par type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ListType {
    Movies,
    Series,
    Anime,
}

/// Le titre d'une rangée, avant les mots.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum GroupLabel {
    Genre { name: String },
    OtherGenres,
    Decade { decade: i32 },
    Before { year: i32 },
    Letters { from: String, to: String },
    Digits,
    RatingAtLeast { min: f64 },
    RatingBetween { min: f64, max: f64 },
    RatingBelow { max: f64 },
    NoRating,
    Type { r#type: ListType },
}

/// Les tranches de lettres (« A – C », « D – F »…), puis « 0 – 9 ».
pub const LETTER_RANGES: [(char, char); 8] = [
    ('A', 'C'),
    ('D', 'F'),
    ('G', 'I'),
    ('J', 'L'),
    ('M', 'O'),
    ('P', 'R'),
    ('S', 'U'),
    ('V', 'Z'),
];

/// Les paliers de la note (sur 10) : « 8 et plus », « De 7 à 8 », « De 6 à 7 », « Moins de 6 ».
pub const RATING_STEPS: [f64; 3] = [8.0, 7.0, 6.0];

/// La première décennie qui a sa rangée ; ce qui la précède est réuni (« Avant 1970 »).
pub const FIRST_DECADE: i32 = 1970;

/// Un genre de moins de titres que ça rejoint « Autres genres ».
pub const SMALL_GENRE: usize = 3;

/// La première lettre d'un titre, sans accent ni signe, en majuscule ; `None`
/// s'il ne porte ni lettre ni chiffre.
pub fn initial_of(title: &str) -> Option<char> {
    title.chars().find_map(ascii_base).map(|c| c.to_ascii_uppercase())
}

/// L'index de la tranche de lettres d'un titre ; `LETTER_RANGES.len()` : « 0 – 9 ».
pub fn letter_range_of(title: &str) -> usize {
    initial_of(title)
        .and_then(|initial| {
            LETTER_RANGES
                .iter()
                .position(|(from, to)| (*from..=*to).contains(&initial))
        })
        .unwrap_or(LETTER_RANGES.len())
}

pub fn letter_label(index: usize) -> GroupLabel {
    match LETTER_RANGES.get(index) {
        Some((from, to)) => GroupLabel::Letters {
            from: from.to_string(),
            to: to.to_string(),
        },
        None => GroupLabel::Digits,
    }
}

/// Le palier d'une note : son index dans `RATING_STEPS`, `RATING_STEPS.len()`
/// en dessous du dernier, `None` sans note.
pub fn rating_step_of(rating: Option<f64>) -> Option<usize> {
    let rating = rating.filter(|value| value.is_finite() && *value > 0.0)?;
    Some(
        RATING_STEPS
            .iter()
            .position(|min| rating >= *min)
            .unwrap_or(RATING_STEPS.len()),
    )
}

pub fn rating_label(step: Option<usize>) -> GroupLabel {
    match step {
        None => GroupLabel::NoRating,
        Some(0) => GroupLabel::RatingAtLeast { min: RATING_STEPS[0] },
        Some(step) if step >= RATING_STEPS.len() => GroupLabel::RatingBelow {
            max: RATING_STEPS[RATING_STEPS.len() - 1],
        },
        Some(step) => GroupLabel::RatingBetween {
            min: RATING_STEPS[step],
            max: RATING_STEPS[step - 1],
        },
    }
}

/// La décennie d'une année (2014 → 2010).
pub fn decade_of(year: i32) -> i32 {
    year.div_euclid(10) * 10
}
