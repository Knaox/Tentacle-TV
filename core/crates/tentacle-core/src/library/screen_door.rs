//! Sur la porte : les règles que les ÉCRANS de la bibliothèque lisent en dessinant — la bannière
//! qui tourne, le surlignage d'une recherche, la ligne d'une personne trouvée, l'ordre des états
//! d'une carte, les mots d'un passage hors ligne. Par lot : une liste entière en une demande.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::cards::markers::{CARD_STATUS_ORDER, CardStatusKind};
use super::health::connectivity::{
    CONNECTIVITY_OFFLINE_MODE_KEY, ConnectivityCase, ConnectivityCopy, connectivity_copy_here,
};
use super::home::billboard::{self, BillboardActivity, BillboardPlacement};
use super::search::highlight::{highlight_ranges_utf16, query_terms};
use super::search::search_labels::{SearchText, person_meta};

/// Les temps de la bannière (millisecondes).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BillboardTimings {
    pub rotate_ms: f64,
    /// Personne devant l'écran depuis autant : la rotation s'arrête.
    pub idle_ms: f64,
    pub crossfade_ms: f64,
    pub entry_fade_ms: f64,
}

/// La ligne d'une personne : ses parts, puis le nombre de ses titres quand elle a des rôles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchPersonMeta {
    pub parts: Vec<SearchText>,
    pub tail: Option<SearchText>,
}

/// Les mots d'un cas de connectivité, ici.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConnectivityWords {
    pub copy: ConnectivityCopy,
    /// La ligne « l'application est en mode hors ligne ».
    pub offline_mode_key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum LibraryScreenIntent {
    BillboardTimings,
    /// Ce que la bannière fait tourner, là où elle est.
    BillboardActivity {
        placement: BillboardPlacement,
    },
    /// Personne devant l'écran ?
    BillboardIdle {
        since_last_input_ms: f64,
    },
    /// Ce qu'il reste de la diapositive en cours, quand la rotation reprend.
    BillboardRemaining {
        rotate_ms: f64,
        cycle_started_at: f64,
        now: f64,
    },
    /// Les plages à surligner dans chaque texte, `[début, fin)` en unités UTF-16 (`slice` de
    /// JavaScript). `terms` : les termes pliés que `searchPalette` rend ; sinon, ceux de `query`.
    SearchHighlights {
        texts: Vec<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        terms: Option<Vec<String>>,
        #[serde(default)]
        query: String,
    },
    /// Les lignes de personnes trouvées (telles que `searchQuery` et `searchDiscover` les rendent).
    SearchPeopleMeta {
        #[ts(type = "Array<unknown>")]
        people: Vec<Value>,
    },
    /// Les états d'une carte et ses bascules, de gauche à droite.
    CardStatusOrder,
    /// Les mots d'un passage hors ligne ; `direct` : sans serveur Tentacle, Jellyfin est le serveur.
    ConnectivityWords {
        kind: ConnectivityCase,
        #[serde(default)]
        direct: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum LibraryScreenAnswer {
    BillboardTimings(BillboardTimings),
    BillboardActivity(BillboardActivity),
    BillboardIdle(bool),
    BillboardRemaining(f64),
    SearchHighlights(Vec<Vec<(usize, usize)>>),
    SearchPeopleMeta(Vec<SearchPersonMeta>),
    CardStatusOrder(Vec<CardStatusKind>),
    ConnectivityWords(ConnectivityWords),
}

pub fn handle(intent: LibraryScreenIntent) -> LibraryScreenAnswer {
    use LibraryScreenAnswer as A;
    use LibraryScreenIntent as I;
    match intent {
        I::BillboardTimings => A::BillboardTimings(BillboardTimings {
            rotate_ms: billboard::BILLBOARD_ROTATE_MS,
            idle_ms: billboard::BILLBOARD_IDLE_MS,
            crossfade_ms: billboard::BILLBOARD_CROSSFADE_MS,
            entry_fade_ms: billboard::BILLBOARD_ENTRY_FADE_MS,
        }),
        I::BillboardActivity { placement } => A::BillboardActivity(billboard::billboard_activity(placement)),
        I::BillboardIdle { since_last_input_ms } => A::BillboardIdle(billboard::billboard_idle(since_last_input_ms)),
        I::BillboardRemaining {
            rotate_ms,
            cycle_started_at,
            now,
        } => A::BillboardRemaining(billboard::remaining_in_cycle(rotate_ms, cycle_started_at, now)),
        I::SearchHighlights { texts, terms, query } => {
            let terms = terms.unwrap_or_else(|| query_terms(&query));
            A::SearchHighlights(texts.iter().map(|text| highlight_ranges_utf16(text, &terms)).collect())
        }
        I::SearchPeopleMeta { people } => A::SearchPeopleMeta(
            people
                .iter()
                .map(|person| {
                    let (parts, tail) = person_meta(person);
                    SearchPersonMeta { parts, tail }
                })
                .collect(),
        ),
        I::CardStatusOrder => A::CardStatusOrder(CARD_STATUS_ORDER.to_vec()),
        I::ConnectivityWords { kind, direct } => A::ConnectivityWords(ConnectivityWords {
            copy: connectivity_copy_here(kind, direct),
            offline_mode_key: CONNECTIVITY_OFFLINE_MODE_KEY.to_owned(),
        }),
    }
}
