//! RETROUVER sur le disque les titres dont la base a perdu la ligne : le nom d'un média dit son titre,
//! sa source et sa variante (`media/<titre>/original-<source>.<ext>`), et sa photo (`meta/<titre>/item.json`)
//! dit le reste. Ils reviennent, complets, au compte de l'appareil.
//!
//! Un transfert interrompu (`.part`) n'est pas repris ainsi : sans sa ligne, rien ne dit où il en était.
//! Un morceau de musique non plus : sa fiche n'existe que dans la base. Leurs fichiers restent où ils sont.

use rusqlite::{Connection, params};
use serde_json::Value;

use crate::offline::engine::db::DbResult;
use crate::offline::engine::files::Volume;
use crate::offline::engine::meta::{MetaSpec, upsert_item_meta};
use crate::offline::engine::rows::OfflineVariant;
use crate::offline::engine::store::{FileIdentity, find_file};

/// Ajoute à `base` les titres du disque qu'elle ignore ; rend combien.
pub(super) fn add_missing(base: &Connection, volume: &Volume, account: &str, now_ms: i64) -> DbResult<usize> {
    let mut added = 0;
    let media = volume.files.join(&[&volume.root, "media"]);
    for item_id in volume.files.list_dirs(&media) {
        let dir = volume.files.join(&[&media, &item_id]);
        for name in volume.files.list_files(&dir) {
            let Some(identity) = identity_of(&item_id, &name) else {
                continue;
            };
            if find_file(base, &identity)?.is_some() {
                continue;
            }
            let Some(meta) = photographed(volume, &item_id) else {
                continue;
            };
            let size = volume.files.size(&volume.files.join(&[&dir, &name])).unwrap_or(0);
            if size > 0 {
                add(
                    base,
                    &identity,
                    &format!("media/{item_id}/{name}"),
                    size,
                    account,
                    now_ms,
                )?;
                upsert_item_meta(base, &meta, now_ms)?;
                added += 1;
            }
        }
    }
    Ok(added)
}

fn add(
    base: &Connection,
    identity: &FileIdentity,
    rel_path: &str,
    size: i64,
    account: &str,
    now_ms: i64,
) -> DbResult<()> {
    base.execute(
        "INSERT INTO files (item_id, media_source_id, variant, preset, rel_path, bytes_done, status,
                            created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 'complete', ?, ?)",
        params![
            identity.item_id,
            identity.media_source_id,
            identity.variant.as_str(),
            identity.preset,
            rel_path,
            size,
            now_ms,
            now_ms
        ],
    )?;
    base.execute(
        "INSERT OR IGNORE INTO claims (jellyfin_user_id, file_id, created_at) VALUES (?, ?, ?)",
        params![account, base.last_insert_rowid(), now_ms],
    )?;
    Ok(())
}

/// Le nom d'un média, tel que `media_rel_path` le compose ; `None` : un `.part`, une pochette, un reste.
fn identity_of(item_id: &str, name: &str) -> Option<FileIdentity> {
    let (stem, extension) = name.rsplit_once('.')?;
    if matches!(extension, "part" | "finalizing" | "resume") {
        return None;
    }
    let (variant, source, preset) = if let Some(source) = stem.strip_prefix("original-") {
        (OfflineVariant::Original, source, None)
    } else {
        let (source, preset) = stem.strip_prefix("light-")?.rsplit_once('-')?;
        (OfflineVariant::Light, source, Some(preset.to_owned()))
    };
    // Un autre suffixe après l'extension (`film.mkv.part`) laisserait un point dans la source.
    (!source.is_empty() && !source.contains('.')).then(|| FileIdentity {
        item_id: item_id.to_owned(),
        media_source_id: source.to_owned(),
        variant,
        preset,
    })
}

/// La fiche d'un titre d'après sa photo ; `None` : pas de photo d'un film ou d'un épisode.
fn photographed(volume: &Volume, item_id: &str) -> Option<MetaSpec> {
    let photo = volume.files.join(&[&volume.root, "meta", item_id, "item.json"]);
    let item: Value = serde_json::from_slice(&volume.files.read_bytes(&photo).ok()?).ok()?;
    let text = |key: &str| item.get(key).and_then(Value::as_str).map(str::to_owned);
    let number = |key: &str| item.get(key).and_then(Value::as_i64);
    let episode = match item.get("Type").and_then(Value::as_str) {
        Some("Episode") => true,
        Some("Movie" | "Video") => false,
        _ => return None,
    };
    Some(MetaSpec {
        item_id: item_id.to_owned(),
        kind: if episode { "episode" } else { "movie" }.to_owned(),
        series_id: episode.then(|| text("SeriesId")).flatten(),
        season_id: episode.then(|| text("SeasonId")).flatten(),
        library_id: None,
        runtime_ticks: number("RunTimeTicks"),
        title: text("Name"),
        series_name: episode.then(|| text("SeriesName")).flatten(),
        index_number: episode.then(|| number("IndexNumber")).flatten(),
        parent_index_number: episode.then(|| number("ParentIndexNumber")).flatten(),
    })
}
