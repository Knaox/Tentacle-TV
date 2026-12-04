//! Garder hors ligne la MUSIQUE (Octave) : la mise en file d'un lot de titres,
//! dans le MÊME moteur que les films — portage de `core/musicKeep.ts`.
//!
//! Un titre gardé est un fichier comme un autre (mêmes tables `files` et
//! `claims`, même file, même contrôle d'espace) dont la fiche vit dans
//! `music_meta` et dont le média se tire d'un chemin du serveur Tentacle
//! (`files.source_path`). Le refus d'espace est GLOBAL, comme pour une
//! saison : un album à moitié gardé n'est pas un album gardé.

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::art_url::{is_public_art_url, is_session_jellyfin_art};
use super::keys::{is_library_download_path, is_server_path, music_item_id, utf16_len};
use super::version::{SourceVersion, light_version, original_version};
use crate::offline::engine::enqueue::{EnqueueError, OfflineEnqueueOutcome};
use crate::offline::engine::paths::has_capacity;
use crate::offline::engine::queue::pending_bytes;
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};
use crate::offline::engine::store::{ClaimSpec, FileIdentity, claim_or_create_file, find_file};

/// Un `trackJson` démesuré n'est pas un titre : borne de la fiche gardée.
const MAX_TRACK_JSON: usize = 32 * 1024;

/// Un titre à garder, tel que la page le décrit (`MusicKeepItem`).
///
/// `origin` et `variant` restent des CHAÎNES : une valeur inconnue est un
/// `invalid-item` de la validation, comme dans le TypeScript.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineMusicKeepItem {
    /// `jf:<id Jellyfin>` ou `ext:<extension>:<identifiant>`.
    pub track_key: String,
    #[ts(type = "\"library\" | \"external\"")]
    pub origin: String,
    /// Chemin du média sur le serveur Tentacle (requête comprise) — jamais une autre origine.
    pub source_path: String,
    #[ts(as = "OfflineVariant")]
    pub variant: String,
    /// Palier de l'Allégé audio (`a256`), `null` pour l'original.
    pub preset: Option<String>,
    /// Extension du fichier ORIGINAL (`flac`, `mp3`…) ; l'Allégé est toujours un `m4a`.
    pub container_ext: String,
    /// Taille EXACTE (original de la bibliothèque) — contrôle d'intégrité final.
    pub expected_size: Option<i64>,
    /// Estimation pour le contrôle d'espace.
    pub estimated_size: Option<i64>,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_key: Option<String>,
    pub disc_number: Option<i64>,
    pub track_number: Option<i64>,
    pub duration_ms: Option<i64>,
    /// Pochette : un chemin du serveur (le jeton n'en sort pas), ou — titre
    /// d'ailleurs — une adresse https publique ; sinon `null`.
    pub artwork_path: Option<String>,
    /// Le titre tel que l'interface le montre (JSON), pour l'afficher sans réseau.
    pub track_json: String,
}

fn valid_ext(value: &str) -> bool {
    (1..=5).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

/// La pochette d'un titre : un chemin du serveur, (titre d'ailleurs) une
/// adresse https publique, ou — en direct — une image du Jellyfin de la session.
fn artwork_allowed(item: &OfflineMusicKeepItem, direct_jellyfin: Option<&str>) -> bool {
    item.artwork_path.as_deref().is_none_or(|path| {
        is_server_path(path)
            || (item.origin == "external" && is_public_art_url(path))
            || (item.origin == "library" && direct_jellyfin.is_some_and(|base| is_session_jellyfin_art(path, base)))
    })
}

/// La source d'un titre : une route du serveur, ou — titre de la bibliothèque,
/// en direct — son fichier chez Jellyfin (`/Items/<id>/Download`).
fn source_allowed(item: &OfflineMusicKeepItem) -> bool {
    is_server_path(&item.source_path)
        || (item.origin == "library" && is_library_download_path(&item.source_path, &item.track_key))
}

fn valid_item(item: &OfflineMusicKeepItem, direct_jellyfin: Option<&str>) -> bool {
    music_item_id(&item.track_key).is_some()
        && (item.origin == "library") == item.track_key.starts_with("jf:")
        && source_allowed(item)
        && artwork_allowed(item, direct_jellyfin)
        && OfflineVariant::parse(&item.variant).is_some()
        && item.preset.as_deref().is_none_or(valid_ext)
        && valid_ext(&item.container_ext)
        && !item.title.is_empty()
        && utf16_len(&item.track_json) <= MAX_TRACK_JSON
}

/// Valide le lot ; refuse avec un code STABLE (`empty-batch`, `invalid-item`).
pub fn validate_music_batch(items: &[OfflineMusicKeepItem], direct_jellyfin: Option<&str>) -> Result<(), EnqueueError> {
    if items.is_empty() {
        return Err(EnqueueError::EmptyBatch);
    }
    if items.iter().all(|item| valid_item(item, direct_jellyfin)) {
        Ok(())
    } else {
        Err(EnqueueError::InvalidItem)
    }
}

/// Chemin relatif du média d'un titre — figé : le changer rendrait l'existant invisible. Seule une
/// VERSION de plus (le fichier du serveur remplacé, `version.rs`) porte sa marque.
pub fn music_rel_path(item_id: &str, item: &OfflineMusicKeepItem, version: SourceVersion) -> String {
    if item.variant == "light" {
        let preset = item.preset.as_deref().unwrap_or("a256");
        return match version.0 {
            // Un Allégé d'une autre source (`version.rs`, vague 4L) : à côté du premier.
            Some(source) => format!("media/{item_id}/audio-{preset}-{source}.m4a"),
            None => format!("media/{item_id}/audio-{preset}.m4a"),
        };
    }
    format!("media/{item_id}/{}.{}", version.file_stem(), item.container_ext)
}

/// Un titre n'a qu'une source : son identifiant d'item en tient lieu (une version de plus : `version.rs`).
fn identity_of(item_id: &str, item: &OfflineMusicKeepItem, version: SourceVersion) -> Option<FileIdentity> {
    let variant = OfflineVariant::parse(&item.variant)?;
    Some(FileIdentity {
        item_id: item_id.to_owned(),
        media_source_id: version.media_source_id(item_id),
        variant,
        preset: item.preset.clone().filter(|_| variant == OfflineVariant::Light),
    })
}

fn upsert_music_meta(db: &Connection, item_id: &str, item: &OfflineMusicKeepItem, now_ms: i64) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO music_meta (item_id, track_key, origin, title, artist, album, album_key, disc_number,
                                 track_number, duration_ms, artwork_path, track_json, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(item_id) DO UPDATE SET title = excluded.title, artist = excluded.artist, album = excluded.album,
           album_key = excluded.album_key, disc_number = excluded.disc_number, track_number = excluded.track_number,
           duration_ms = excluded.duration_ms, artwork_path = excluded.artwork_path, track_json = excluded.track_json,
           updated_at = excluded.updated_at",
        params![
            item_id,
            item.track_key,
            item.origin,
            item.title,
            item.artist,
            item.album,
            item.album_key,
            item.disc_number,
            item.track_number,
            item.duration_ms,
            item.artwork_path,
            item.track_json,
            now_ms,
            now_ms
        ],
    )?;
    Ok(())
}

/// Un lot validé : chaque titre avec son identifiant d'item, sa version et son identité de fichier.
type Planned<'a> = Vec<(String, SourceVersion, FileIdentity, &'a OfflineMusicKeepItem)>;

fn plan<'a>(db: &Connection, items: &'a [OfflineMusicKeepItem]) -> Result<Planned<'a>, EnqueueError> {
    items
        .iter()
        .map(|item| {
            let item_id = music_item_id(&item.track_key).ok_or(EnqueueError::InvalidItem)?;
            // L'original d'un titre de la bibliothèque dont le fichier a changé : une version de plus.
            let version = match (item.origin.as_str(), item.variant.as_str()) {
                ("library", "original") => original_version(db, &item_id, item.expected_size)?,
                // L'Allégé d'un titre dont la SOURCE a changé (vague 4L) : une version de plus aussi.
                ("library", "light") => light_version(db, &item_id, item.preset.as_deref(), &item.source_path)?,
                _ => SourceVersion(None),
            };
            let identity = identity_of(&item_id, item, version).ok_or(EnqueueError::InvalidItem)?;
            Ok((item_id, version, identity, item))
        })
        .collect()
}

/// Met le lot en file, ou le refuse en bloc faute de place. Un titre déjà
/// gardé (par ce compte ou un autre) ne compte pas : on s'y accroche.
/// `direct_jellyfin` : l'adresse du Jellyfin d'une session DIRECTE (ses
/// pochettes sont acceptées), `None` avec un serveur.
pub fn enqueue_music_batch(
    db: &Connection,
    user_id: &str,
    batch: Vec<OfflineMusicKeepItem>,
    free_bytes: i64,
    now_ms: i64,
    margin: i64,
    direct_jellyfin: Option<&str>,
) -> Result<OfflineEnqueueOutcome, EnqueueError> {
    // Une pochette qu'on ne peut pas garder n'empêche jamais de garder le titre : elle part, lui reste.
    let items: Vec<OfflineMusicKeepItem> = batch
        .into_iter()
        .map(|mut item| {
            if !artwork_allowed(&item, direct_jellyfin) {
                item.artwork_path = None;
            }
            item
        })
        .collect();
    validate_music_batch(&items, direct_jellyfin)?;
    let planned = plan(db, &items)?;

    let mut needed = pending_bytes(db)?;
    for (_, _, identity, item) in &planned {
        let existing = find_file(db, identity)?;
        if existing.is_none_or(|(_, status)| status == OfflineStatus::Canceled) {
            needed = needed.saturating_add(item.estimated_size.or(item.expected_size).unwrap_or(0));
        }
    }
    // Un besoin qui, marge comprise, ne tient plus dans un entier ne tient sur aucun disque.
    let fits = needed.checked_add(margin).is_some() && has_capacity(needed, free_bytes, margin);
    if needed > 0 && !fits {
        return Ok(OfflineEnqueueOutcome {
            accepted: false,
            needed_bytes: needed,
            free_bytes,
            file_ids: Vec::new(),
        });
    }

    let mut file_ids = Vec::with_capacity(planned.len());
    for (item_id, version, identity, item) in planned {
        upsert_music_meta(db, &item_id, item, now_ms)?;
        let light = item.variant == "light";
        let claim = ClaimSpec {
            identity,
            user_id: user_id.to_owned(),
            rel_path: music_rel_path(&item_id, item, version),
            // L'Allégé n'a pas de taille exacte : son estimation donne un total à la barre.
            expected_size: item.expected_size.or(if light { item.estimated_size } else { None }),
            auto_delete_after_watch: false,
            now_ms,
        };
        let outcome = claim_or_create_file(db, &claim)?;
        // Posé à chaque fois : une adresse d'extension a pu changer depuis le premier essai.
        db.execute(
            "UPDATE files SET source_path = ? WHERE id = ?",
            params![item.source_path, outcome.file_id],
        )?;
        file_ids.push(outcome.file_id);
    }
    Ok(OfflineEnqueueOutcome {
        accepted: true,
        needed_bytes: needed,
        free_bytes,
        file_ids,
    })
}
