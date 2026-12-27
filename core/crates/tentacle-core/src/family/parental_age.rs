//! L'ÂGE MAXIMAL du contrôle parental simplifié (TV, mobile) — pendant de
//! `familyParentalAge.ts`. La TV ne montre pas l'échelle de Jellyfin :
//! quelques PALIERS lisibles, « Tout public », « 6 ans »… « Sans limite ».
//! Derrière, c'est toujours un score de la table de Jellyfin que le serveur
//! (ou Jellyfin lui-même) applique : le client n'est qu'un affichage simplifié.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::parental::GuestParentalControls;

/// Les âges des paliers, du plus strict au plus large (0 : « Tout public »).
pub const PARENTAL_AGE_TIERS: [i64; 5] = [0, 6, 10, 12, 16];
pub const PARENTAL_AGE_NONE_KEY: &str = "none";
pub const PARENTAL_AGE_CUSTOM_KEY: &str = "custom";

pub fn parental_age_key(age: i64) -> String {
    format!("age:{age}")
}

/// Une note de la table de Jellyfin (`parentalOptions`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ParentalRating {
    pub name: String,
    #[ts(type = "number")]
    pub score: i64,
    #[ts(type = "number | null")]
    pub sub_score: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum ParentalAgeChoice {
    Age {
        key: String,
        #[ts(type = "number")]
        age: i64,
        #[ts(type = "number")]
        score: i64,
    },
    None {
        key: String,
    },
}

impl ParentalAgeChoice {
    fn score(&self) -> Option<i64> {
        match self {
            Self::Age { score, .. } => Some(*score),
            Self::None { .. } => None,
        }
    }

    pub fn key(&self) -> &str {
        match self {
            Self::Age { key, .. } | Self::None { key } => key,
        }
    }
}

/// Ce que le profil a aujourd'hui : un palier, ou un réglage fait ailleurs.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ParentalAgeCurrent {
    Choice {
        key: String,
    },
    Custom {
        key: String,
        #[ts(type = "number")]
        score: i64,
        #[ts(type = "number | null")]
        sub_score: Option<i64>,
        names: Vec<String>,
    },
}

/// Une pastille : un palier, ou le réglage fait ailleurs à SA place dans l'échelle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum ParentalAgeSlot {
    Choice(ParentalAgeChoice),
    Custom(ParentalAgeCurrent),
}

/// Les paliers que la table de Jellyfin permet, puis « Sans limite ». Un palier
/// d'âge A vaut le PLUS GRAND score de la table qui ne dépasse pas A ; deux
/// paliers sur le même score n'en font qu'un, le plus jeune gardé.
pub fn parental_age_choices(ratings: &[ParentalRating]) -> Vec<ParentalAgeChoice> {
    let mut choices: Vec<ParentalAgeChoice> = Vec::new();
    for age in PARENTAL_AGE_TIERS {
        let Some(score) = ratings
            .iter()
            .map(|rating| rating.score)
            .filter(|score| *score <= age)
            .max()
        else {
            continue;
        };
        if choices.iter().any(|choice| choice.score() == Some(score)) {
            continue;
        }
        choices.push(ParentalAgeChoice::Age {
            key: parental_age_key(age),
            age,
            score,
        });
    }
    choices.push(ParentalAgeChoice::None {
        key: PARENTAL_AGE_NONE_KEY.to_owned(),
    });
    choices
}

/// Les noms d'une note dans la table de Jellyfin. Sans sous-note : chaque nom
/// de ce score. Avec une sous-note : ses noms à elle, sinon ceux du score.
pub fn parental_rating_names(ratings: &[ParentalRating], score: i64, sub_score: Option<i64>) -> Vec<String> {
    let same_score: Vec<&ParentalRating> = ratings.iter().filter(|rating| rating.score == score).collect();
    let exact: Vec<&ParentalRating> = same_score
        .iter()
        .copied()
        .filter(|rating| rating.sub_score == sub_score)
        .collect();
    let named = if sub_score.is_none() || exact.is_empty() {
        same_score
    } else {
        exact
    };
    let mut names: Vec<String> = Vec::new();
    for rating in named {
        if !names.contains(&rating.name) {
            names.push(rating.name.clone());
        }
    }
    names
}

/// Une sous-note qui laisse passer TOUTES les entrées de son score ne
/// restreint rien de plus que le score seul.
fn covers_whole_score(ratings: &[ParentalRating], score: i64, sub_score: Option<i64>) -> bool {
    let Some(sub_score) = sub_score else {
        return true;
    };
    ratings
        .iter()
        .filter(|rating| rating.score == score)
        .all(|rating| rating.sub_score.is_none_or(|sub| sub <= sub_score))
}

/// Le palier qui correspond à la note posée ; sinon le réglage tel quel, avec
/// ses noms dans la table.
pub fn current_parental_age(
    choices: &[ParentalAgeChoice],
    controls: &GuestParentalControls,
    ratings: &[ParentalRating],
) -> ParentalAgeCurrent {
    let Some(score) = controls.max_parental_rating else {
        return ParentalAgeCurrent::Choice {
            key: PARENTAL_AGE_NONE_KEY.to_owned(),
        };
    };
    let sub_score = controls.max_parental_sub_rating;
    let matched = choices
        .iter()
        .find(|choice| choice.score() == Some(score))
        .filter(|_| covers_whole_score(ratings, score, sub_score));
    match matched {
        Some(choice) => ParentalAgeCurrent::Choice {
            key: choice.key().to_owned(),
        },
        None => ParentalAgeCurrent::Custom {
            key: PARENTAL_AGE_CUSTOM_KEY.to_owned(),
            score,
            sub_score,
            names: parental_rating_names(ratings, score, sub_score),
        },
    }
}

/// Le contrôle ENTIER à envoyer pour ce palier : seule la note change (sans
/// sous-note) ; le reste, réglé ailleurs, repart tel quel.
pub fn with_parental_age(controls: &GuestParentalControls, choice: &ParentalAgeChoice) -> GuestParentalControls {
    GuestParentalControls {
        max_parental_rating: choice.score(),
        max_parental_sub_rating: None,
        ..controls.clone()
    }
}

/// Le plafond est-il plus strict que ce palier ? Alors Jellyfin appliquera le
/// plafond : la vue le dit, sans interdire le choix. `ceiling` : la note
/// maximale du plafond (rien : pas de plafond, ou sans limite).
pub fn capped_by_ceiling(choice: &ParentalAgeChoice, ceiling: Option<i64>) -> bool {
    ceiling.is_some_and(|ceiling| choice.score().is_none_or(|score| score > ceiling))
}

/// L'ordre des pastilles : les paliers, et un réglage fait ailleurs à SA place
/// dans l'échelle (avant le premier palier plus large).
pub fn parental_age_slots(choices: &[ParentalAgeChoice], current: &ParentalAgeCurrent) -> Vec<ParentalAgeSlot> {
    let mut slots: Vec<ParentalAgeSlot> = choices.iter().cloned().map(ParentalAgeSlot::Choice).collect();
    if let ParentalAgeCurrent::Custom { score, .. } = current {
        let at = choices
            .iter()
            .position(|choice| choice.score().is_none_or(|other| other > *score))
            .unwrap_or(slots.len());
        slots.insert(at, ParentalAgeSlot::Custom(current.clone()));
    }
    slots
}

/// Ce qui est retenu (palier ou réglage fait ailleurs) dépasse-t-il le plafond ?
pub fn current_capped_by_ceiling(
    choices: &[ParentalAgeChoice],
    current: &ParentalAgeCurrent,
    ceiling: Option<i64>,
) -> bool {
    match current {
        ParentalAgeCurrent::Custom { score, .. } => ceiling.is_some_and(|ceiling| *score > ceiling),
        ParentalAgeCurrent::Choice { key } => choices
            .iter()
            .find(|choice| choice.key() == key)
            .is_some_and(|choice| capped_by_ceiling(choice, ceiling)),
    }
}
