//! La musique gardée sur l'appareil, lue pour Octave : les titres d'un compte
//! (« Sur cet appareil ») et les albums et playlists gardés en entier —
//! portage de `core/musicLibrary.ts` (hors la pochette, tirée ailleurs).
//!
//! Tout est PAR COMPTE (les claims) : deux comptes partagent un fichier,
//! chacun ne voit que ce qu'il a gardé. Les formes sont celles qu'Octave
//! consomme déjà (`octave::offline::kept`), un titre portant en plus son
//! `relPath`.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::octave::offline::kept::{KeptMusicCollection, KeptMusicTrack};
use crate::offline::engine::db::DbResult;
use crate::offline::engine::rows::{FILE_COLS, map_file_row};
use crate::offline::rules::js_json::{JsValue, js_json_stringify};
use crate::offline::rules::retry::PREPARE_PHASE;

/// Ce qui RETIENT des titres, à écrire (`CollectionInput` : la collection sans
/// `updatedAt`) — un album, une playlist, ou `track`, un titre gardé seul.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineMusicCollectionInput {
    pub key: String,
    #[ts(type = "\"album\" | \"playlist\" | \"track\"")]
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub cover_item_id: Option<String>,
    /// TOUS ses titres, dans leur ordre.
    pub track_keys: Vec<String>,
}

fn kind_of(raw: &str) -> &'static str {
    match raw {
        "playlist" => "playlist",
        "track" => "track",
        _ => "album",
    }
}

/// Un titre gardé : la forme qu'Octave consomme (`KeptMusicTrack`), plus le
/// chemin de son média RELATIF à la racine (`files.rel_path`) — le lecteur
/// d'Octave y résout la copie gardée sans redemander (`musicSource` la
/// revérifie sur le disque).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineMusicTrack {
    #[serde(flatten)]
    pub track: KeptMusicTrack,
    pub rel_path: String,
}

fn map_kept(row: &Row<'_>) -> DbResult<OfflineMusicTrack> {
    let file = map_file_row(row)?;
    let origin: String = row.get("origin")?;
    let rel_path = file.rel_path.clone();
    let track = KeptMusicTrack {
        file_id: file.id,
        item_id: file.item_id,
        track_key: row.get("track_key")?,
        origin: if origin == "external" {
            origin
        } else {
            "library".to_owned()
        },
        variant: file.variant.as_str().to_owned(),
        preset: file.preset,
        status: file.status.as_str().to_owned(),
        error_code: file.error_code,
        paused_by_user: row.get::<_, i64>("paused_by_user")? != 0,
        bytes_done: file.bytes_done,
        expected_size: file.expected_size,
        preparing: Some(file.phase.as_deref() == Some(PREPARE_PHASE)),
        // ⚠️ Sans relance prévue, le TypeScript écrivait `retryAt: null` ; ici la
        // clé est absente — ses lecteurs (`retryAt ?? null`) n'y voient aucune différence.
        retry_at: file.next_retry_at.map(|at| at as f64),
        title: row.get("title")?,
        artist: row.get("artist")?,
        album: row.get("album")?,
        album_key: row.get("album_key")?,
        disc_number: row.get("disc_number")?,
        track_number: row.get("track_number")?,
        duration_ms: row.get("duration_ms")?,
        cover_rel: row.get("cover_rel")?,
        source_path: file.source_path,
        track_json: row.get("track_json")?,
        created_at: row.get("created_at")?,
    };
    Ok(OfflineMusicTrack { track, rel_path })
}

/// Les titres de musique gardés par ce compte, rangés par album, disque, piste, titre.
pub fn list_music_for_user(db: &Connection, user_id: &str) -> DbResult<Vec<OfflineMusicTrack>> {
    let sql = format!(
        "SELECT {FILE_COLS}, files.paused_by_user, files.created_at, m.track_key, m.origin, m.title, m.artist,
                m.album, m.album_key, m.disc_number, m.track_number, m.duration_ms, m.cover_rel, m.track_json
         FROM files
         JOIN claims ON claims.file_id = files.id
         JOIN music_meta m ON m.item_id = files.item_id
         WHERE claims.jellyfin_user_id = ?
         ORDER BY COALESCE(m.album, ''), COALESCE(m.disc_number, 0), COALESCE(m.track_number, 0), m.title, files.id"
    );
    let mut statement = db.prepare(&sql)?;
    let rows = statement.query_map(params![user_id], map_kept)?;
    rows.collect()
}

/// L'item d'une clé de titre gardée, ou `None` s'il n'y a pas de fiche.
pub fn music_item_of_key(db: &Connection, track_key: &str) -> DbResult<Option<String>> {
    db.query_row(
        "SELECT item_id FROM music_meta WHERE track_key = ?",
        params![track_key],
        |row| row.get(0),
    )
    .optional()
}

/// L'item est-il un titre de musique ? (La page des films et la réparation les écartent.)
pub fn is_music_item(db: &Connection, item_id: &str) -> DbResult<bool> {
    let found: Option<i64> = db
        .query_row("SELECT 1 FROM music_meta WHERE item_id = ?", params![item_id], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(found.is_some())
}

/// `JSON.stringify(trackKeys)`.
fn keys_json(keys: &[String]) -> String {
    js_json_stringify(&JsValue::Array(keys.iter().cloned().map(JsValue::String).collect()))
}

/// Garde (ou met à jour) un album ou une playlist gardés en entier.
pub fn save_music_collection(
    db: &Connection,
    user_id: &str,
    collection: &OfflineMusicCollectionInput,
    now_ms: i64,
) -> DbResult<()> {
    db.execute(
        "INSERT INTO music_collections (jellyfin_user_id, collection_key, kind, title, subtitle, cover_item_id,
                                        track_keys_json, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(jellyfin_user_id, collection_key) DO UPDATE SET kind = excluded.kind, title = excluded.title,
           subtitle = excluded.subtitle, cover_item_id = excluded.cover_item_id,
           track_keys_json = excluded.track_keys_json, updated_at = excluded.updated_at",
        params![
            user_id,
            collection.key,
            collection.kind,
            collection.title,
            collection.subtitle,
            collection.cover_item_id,
            keys_json(&collection.track_keys),
            now_ms,
            now_ms
        ],
    )?;
    Ok(())
}

pub fn delete_music_collection(db: &Connection, user_id: &str, key: &str) -> DbResult<()> {
    db.execute(
        "DELETE FROM music_collections WHERE jellyfin_user_id = ? AND collection_key = ?",
        params![user_id, key],
    )?;
    Ok(())
}

/// Les clés gardées ; un JSON illisible ou autre chose qu'un tableau : aucune.
fn parse_keys(raw: &str) -> Vec<String> {
    match serde_json::from_str::<serde_json::Value>(raw) {
        Ok(serde_json::Value::Array(values)) => values
            .into_iter()
            .filter_map(|value| value.as_str().map(str::to_owned))
            .collect(),
        _ => Vec::new(),
    }
}

/// Les collections de ce compte, la plus récemment écrite d'abord.
pub fn list_music_collections(db: &Connection, user_id: &str) -> DbResult<Vec<KeptMusicCollection>> {
    let mut statement = db.prepare(
        "SELECT collection_key, kind, title, subtitle, cover_item_id, track_keys_json, updated_at
         FROM music_collections WHERE jellyfin_user_id = ? ORDER BY updated_at DESC",
    )?;
    let rows = statement.query_map(params![user_id], |row| {
        let kind: String = row.get("kind")?;
        let raw: String = row.get("track_keys_json")?;
        Ok(KeptMusicCollection {
            key: row.get("collection_key")?,
            kind: kind_of(&kind).to_owned(),
            title: row.get("title")?,
            subtitle: row.get("subtitle")?,
            cover_item_id: row.get("cover_item_id")?,
            track_keys: parse_keys(&raw),
            updated_at: row.get("updated_at")?,
        })
    })?;
    rows.collect()
}
