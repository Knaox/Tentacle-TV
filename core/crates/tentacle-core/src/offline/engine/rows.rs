//! Les LIGNES de `files`, telles que la base les rend et que la page les lit.
//!
//! Portage des types de `core/store.ts` (offline-core). Les noms qui
//! traversent sont ceux d'aujourd'hui (`camelCase`) ; `subtitlesJson` est le
//! seul champ INTERNE (la liste des side-cars à récupérer) : il ne se
//! sérialise pas — c'est le `publicFile` du TypeScript.

use rusqlite::Row;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::db::DbResult;

/// `original` (le fichier tel quel) ou `light` (l'allégé, transcodé).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineVariant {
    Original,
    Light,
}

impl OfflineVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Light => "light",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "original" => Some(Self::Original),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

/// ⚠️ Statuts de base, jamais renommés (`downloading` n'est pas un texte visible).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineStatus {
    Queued,
    Downloading,
    Paused,
    Complete,
    Error,
    Canceled,
}

impl OfflineStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Downloading => "downloading",
            Self::Paused => "paused",
            Self::Complete => "complete",
            Self::Error => "error",
            Self::Canceled => "canceled",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "queued" => Self::Queued,
            "downloading" => Self::Downloading,
            "paused" => Self::Paused,
            "complete" => Self::Complete,
            "error" => Self::Error,
            "canceled" => Self::Canceled,
            _ => return None,
        })
    }
}

/// Une ligne de `files`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineFile {
    pub id: i64,
    pub item_id: String,
    pub media_source_id: String,
    pub variant: OfflineVariant,
    pub preset: Option<String>,
    pub rel_path: String,
    #[ts(type = "number | null")]
    pub expected_size: Option<i64>,
    pub bytes_done: i64,
    pub status: OfflineStatus,
    pub error_code: Option<String>,
    #[ts(type = "number | null")]
    pub audio_stream_index: Option<i64>,
    #[ts(type = "number | null")]
    pub burn_subtitle_index: Option<i64>,
    #[serde(skip_serializing)]
    #[ts(skip)]
    pub subtitles_json: Option<String>,
    /// Échecs enchaînés depuis la dernière réussite ou le dernier geste.
    pub retry_count: i64,
    #[ts(type = "number | null")]
    pub last_error_at: Option<i64>,
    /// Échéance de la relance automatique, `null` s'il n'y en a pas.
    #[ts(type = "number | null")]
    pub next_retry_at: Option<i64>,
    /// Étape hors transfert : `null`, `'finalize'` (remux à faire), `'prepare'`.
    pub phase: Option<String>,
    /// Side-cars réellement sur le disque ; `null` : jamais tenté.
    #[ts(type = "number | null")]
    pub subtitles_done: Option<i64>,
    /// Le chemin du média sur le serveur quand la variante ne le dit pas
    /// (musique) ; `null` pour un film, dont l'URL se déduit.
    pub source_path: Option<String>,
}

/// Colonnes de `files`, PRÉFIXÉES — les requêtes joignent `claims` et `item_meta`.
pub const FILE_COLS: &str = "files.id, files.item_id, files.media_source_id, files.variant,
   files.preset, files.rel_path, files.expected_size, files.bytes_done, files.status,
   files.error_code, files.audio_stream_index, files.burn_subtitle_index, files.subtitles_json,
   files.retry_count, files.last_error_at, files.next_retry_at, files.phase,
   files.subtitles_done, files.source_path";

/// Une valeur hors de ce que le schéma permet : une incohérence entre le code
/// et la base, donc un défaut — on échoue, avec le nom de la colonne.
fn unexpected(column: &'static str) -> rusqlite::Error {
    rusqlite::Error::InvalidColumnName(column.to_owned())
}

pub fn map_file_row(row: &Row<'_>) -> DbResult<OfflineFile> {
    let variant: String = row.get("variant")?;
    let status: String = row.get("status")?;
    Ok(OfflineFile {
        id: row.get("id")?,
        item_id: row.get("item_id")?,
        media_source_id: row.get("media_source_id")?,
        variant: OfflineVariant::parse(&variant).ok_or_else(|| unexpected("variant"))?,
        preset: row.get("preset")?,
        rel_path: row.get("rel_path")?,
        expected_size: row.get("expected_size")?,
        bytes_done: row.get("bytes_done")?,
        status: OfflineStatus::parse(&status).ok_or_else(|| unexpected("status"))?,
        error_code: row.get("error_code")?,
        audio_stream_index: row.get("audio_stream_index")?,
        burn_subtitle_index: row.get("burn_subtitle_index")?,
        subtitles_json: row.get("subtitles_json")?,
        retry_count: row.get("retry_count")?,
        last_error_at: row.get("last_error_at")?,
        next_retry_at: row.get("next_retry_at")?,
        phase: row.get("phase")?,
        subtitles_done: row.get("subtitles_done")?,
        source_path: row.get("source_path")?,
    })
}
