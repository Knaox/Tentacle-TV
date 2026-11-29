//! Le CONTRAT de l'affinité (le swipe de groupe), tel que le serveur le parle —
//! `packages/shared/src/types/watchTogetherAffinity.ts`. Les noms des champs sont
//! ceux du JSON : ils traversent le réseau et ne se renomment jamais.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Le type de titres d'une séance (films et séries HORS animés ; « anime » : les deux, japonais).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityKind")]
pub enum AffinityKind {
    Movie,
    Series,
    Anime,
}

impl AffinityKind {
    /// Les trois, dans l'ordre du choix (`AFFINITY_KINDS`).
    pub const ALL: [Self; 3] = [Self::Movie, Self::Series, Self::Anime];

    pub fn wire(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
            Self::Anime => "anime",
        }
    }

    /// La clé de son nom (`KIND_LABEL_KEY`), dans l'espace `watchTogether`.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Movie => "affinityKindMovie",
            Self::Series => "affinityKindSeries",
            Self::Anime => "affinityKindAnime",
        }
    }
}

/// Les deux verdicts du swipe de groupe, rien d'autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityVerdict")]
pub enum AffinityVerdict {
    Like,
    Dislike,
}

impl AffinityVerdict {
    pub fn wire(self) -> &'static str {
        match self {
            Self::Like => "like",
            Self::Dislike => "dislike",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityParticipant")]
pub struct AffinityParticipant {
    pub user_id: String,
    /// Cartes jugées pendant la séance.
    pub judged: f64,
    #[serde(default)]
    pub joined_at: f64,
}

/// Un titre que TOUS les participants ont aimé : la proposition faite à tous.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityMatch")]
pub struct AffinityMatch {
    pub key: String,
    pub item_id: String,
    /// `"movie"` ou `"tv"`.
    pub media_type: String,
    pub title: String,
    #[serde(default)]
    pub year: Option<f64>,
    pub liked_by: Vec<String>,
    #[serde(default)]
    pub at: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityState")]
pub struct AffinityState {
    /// Change à chaque lancement, reprise et changement de type.
    pub session_id: f64,
    /// Compteur monotone par salle : un état plus vieux que celui qu'on tient est ignoré.
    pub seq: f64,
    pub kind: AffinityKind,
    pub started_by: String,
    #[serde(default)]
    pub started_at: f64,
    pub deck_size: f64,
    pub participants: Vec<AffinityParticipant>,
    /// Les matchs en attente, du plus ancien au plus récent ; le premier est proposé à tous.
    pub proposals: Vec<AffinityMatch>,
}

impl AffinityState {
    pub fn has_participant(&self, user_id: &str) -> bool {
        self.participants
            .iter()
            .any(|participant| participant.user_id == user_id)
    }
}

/// Le message `wt:affinity` : l'état poussé à chaque changement (`null` : refermée).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AffinityMessage {
    pub state: Option<AffinityState>,
    pub cause: String,
    #[serde(default)]
    pub origin_user_id: Option<String>,
    #[serde(default)]
    pub match_keys: Vec<String>,
    #[serde(default, rename = "match")]
    pub matched: Option<AffinityMatch>,
}

/// `GET /affinity/kinds` : les titres de chaque type que tout le groupe peut lire, et les reprises.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityKinds")]
pub struct AffinityKinds {
    pub movie: Option<f64>,
    pub series: Option<f64>,
    pub anime: Option<f64>,
    /// Les types dont une séance refermée attend : les lancer la reprend.
    pub resume: Vec<AffinityKind>,
}

impl AffinityKinds {
    pub fn count(&self, kind: AffinityKind) -> Option<f64> {
        match kind {
            AffinityKind::Movie => self.movie,
            AffinityKind::Series => self.series,
            AffinityKind::Anime => self.anime,
        }
    }

    pub fn set_count(&mut self, kind: AffinityKind, count: f64) {
        let slot = match kind {
            AffinityKind::Movie => &mut self.movie,
            AffinityKind::Series => &mut self.series,
            AffinityKind::Anime => &mut self.anime,
        };
        *slot = Some(count);
    }
}
