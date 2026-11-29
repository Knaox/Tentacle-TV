//! Ce que la mise en file reçoit et rend — les types de `core/enqueue.ts`
//! (offline-core). Les noms qui traversent sont ceux d'aujourd'hui.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::listing::OfflineKind;
use super::rows::OfflineVariant;
use super::subs::OfflineSubtitleSpec;

/// Un titre tel que l'INTERFACE le décrit : ce qui est absent est facultatif,
/// `null` ou omis. `normalize_enqueue_item` en fait un `EnqueueItem`, où tout
/// absent vaut `None`.
///
/// `variant` et `kind` restent des CHAÎNES : une valeur inconnue est un
/// `invalid-item` de la validation, comme dans le TypeScript — pas un refus
/// de lecture de l'intention.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineEnqueueItemInput {
    pub item_id: String,
    pub media_source_id: String,
    #[ts(as = "OfflineVariant")]
    pub variant: String,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub preset: Option<String>,
    pub container_ext: String,
    /// Taille EXACTE (Original seulement) — contrôle d'intégrité final.
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub expected_size: Option<i64>,
    /// Estimation pour le contrôle d'espace (Allégé : durée × débit × 1,15).
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub estimated_size: Option<i64>,
    #[ts(as = "OfflineKind")]
    pub kind: String,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub series_id: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub season_id: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub library_id: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub runtime_ticks: Option<i64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub title: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub series_name: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub index_number: Option<i64>,
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub parent_index_number: Option<i64>,
    pub auto_delete_after_watch: bool,
    /// Délai d'auto-suppression après visionnage (minutes, 0 = immédiat).
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub auto_delete_delay_minutes: Option<i64>,
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub audio_stream_index: Option<i64>,
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub burn_subtitle_index: Option<i64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub subtitles: Option<Vec<OfflineSubtitleSpec>>,
}

/// Un titre à mettre en file, tout absent valant `None`.
#[derive(Clone, Debug, PartialEq)]
pub struct EnqueueItem {
    pub item_id: String,
    pub media_source_id: String,
    /// `original` ou `light` — validé par `validate_batch`.
    pub variant: String,
    pub preset: Option<String>,
    pub container_ext: String,
    /// Taille EXACTE (Original seulement) — contrôle d'intégrité final.
    pub expected_size: Option<i64>,
    /// Estimation pour le contrôle d'espace (Allégé : durée × débit × 1,15).
    pub estimated_size: Option<i64>,
    /// `movie` ou `episode` — validé par `validate_batch`.
    pub kind: String,
    pub series_id: Option<String>,
    pub season_id: Option<String>,
    pub library_id: Option<String>,
    pub runtime_ticks: Option<i64>,
    pub title: Option<String>,
    pub series_name: Option<String>,
    pub index_number: Option<i64>,
    pub parent_index_number: Option<i64>,
    pub auto_delete_after_watch: bool,
    pub auto_delete_delay_minutes: i64,
    pub audio_stream_index: Option<i64>,
    pub burn_subtitle_index: Option<i64>,
    pub subtitles: Option<Vec<OfflineSubtitleSpec>>,
}

pub fn normalize_enqueue_item(input: OfflineEnqueueItemInput) -> EnqueueItem {
    EnqueueItem {
        item_id: input.item_id,
        media_source_id: input.media_source_id,
        variant: input.variant,
        preset: input.preset,
        container_ext: input.container_ext,
        expected_size: input.expected_size,
        estimated_size: input.estimated_size,
        kind: input.kind,
        series_id: input.series_id,
        season_id: input.season_id,
        library_id: input.library_id,
        runtime_ticks: input.runtime_ticks,
        title: input.title,
        series_name: input.series_name,
        index_number: input.index_number,
        parent_index_number: input.parent_index_number,
        auto_delete_after_watch: input.auto_delete_after_watch,
        auto_delete_delay_minutes: input.auto_delete_delay_minutes.unwrap_or(0),
        audio_stream_index: input.audio_stream_index,
        burn_subtitle_index: input.burn_subtitle_index,
        subtitles: input.subtitles,
    }
}

/// Ce que la mise en file répond : acceptée ou refusée EN BLOC.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineEnqueueOutcome {
    pub accepted: bool,
    pub needed_bytes: i64,
    pub free_bytes: i64,
    #[ts(type = "Array<number>")]
    pub file_ids: Vec<i64>,
}

/// Ce qui refuse un lot — des codes STABLES, lus tels quels par l'interface.
#[derive(Debug)]
pub enum EnqueueError {
    /// Le lot est vide.
    EmptyBatch,
    /// Un identifiant, une extension, un palier, une variante ou un genre ne
    /// peut pas entrer dans un nom de fichier.
    InvalidItem,
    /// La base locale a refusé.
    Db(rusqlite::Error),
}

impl EnqueueError {
    /// Le code qui traverse la porte.
    pub fn code(&self) -> &'static str {
        match self {
            Self::EmptyBatch => "empty-batch",
            Self::InvalidItem => "invalid-item",
            Self::Db(_) => "offline_storage",
        }
    }
}

impl From<rusqlite::Error> for EnqueueError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Db(error)
    }
}
