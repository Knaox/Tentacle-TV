//! Résolution de source à la lecture, et progression locale.
//!
//! Portage de `core/playback.ts` (offline-core). `local_source` revérifie le
//! fichier À CHAQUE lecture — existence, et taille exacte pour l'Original. Un
//! fichier supprimé ou tronqué hors de l'application passe en `error` et
//! n'est JAMAIS présenté comme lisible : mieux vaut un titre marqué en défaut
//! qu'un lecteur qui s'ouvre sur du vide.
//!
//! La progression est par compte ; hors ligne, elle alimente aussi la file de
//! resynchronisation vers Jellyfin (`report_queue`). Les positions sont des
//! ticks de Jellyfin (10 000 000 par seconde), rangés tels quels.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::db::DbResult;
use super::file_lookup::complete_file_for_item;
use super::files::Volume;
use super::paths::safe_join;
use super::queue::set_status;
use super::rows::{OfflineStatus, OfflineVariant};
use crate::offline::rules::js_collate::js_locale_compare;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLocalSubtitleFile {
    pub absolute_path: String,
    pub file_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLocalSource {
    pub file_id: i64,
    pub variant: OfflineVariant,
    /// Chemin ABSOLU, passé tel quel à mpv (`loadfile`).
    pub absolute_path: String,
    pub subtitle_files: Vec<OfflineLocalSubtitleFile>,
    pub position_ticks: i64,
    pub played: bool,
    pub auto_delete_after_watch: bool,
    /// Délai après visionnage (minutes, 0 = immédiat) et échéance posée.
    pub auto_delete_delay_minutes: i64,
    #[ts(type = "number | null")]
    pub delete_scheduled_at: Option<i64>,
    /// Méta dénormalisée : le lecteur reste présentable en démarrage cent
    /// pour cent hors ligne, sans aucun DTO du serveur.
    pub title: Option<String>,
    pub series_name: Option<String>,
    #[ts(type = "number | null")]
    pub runtime_ticks: Option<i64>,
    #[ts(type = "number | null")]
    pub index_number: Option<i64>,
    #[ts(type = "number | null")]
    pub parent_index_number: Option<i64>,
    /// Bibliothèque du titre — préférences de pistes hors ligne.
    pub library_id: Option<String>,
    /// Série de l'épisode (`null` pour un film) : « Appliquer à cette série »
    /// l'emporte sur le choix propre à l'épisode, même sans DTO du serveur.
    pub series_id: Option<String>,
    /// Flux audio Jellyfin gardé dans une variante Allégée (une seule piste) ;
    /// `null` pour un Original, qui garde toutes ses pistes. Sert à nommer la
    /// piste comme en ligne (`DisplayTitle` du snapshot).
    #[ts(type = "number | null")]
    pub audio_stream_index: Option<i64>,
}

/// Side-cars présents sur le disque, triés par nom pour un ordre stable —
/// sinon la piste par défaut changerait d'une lecture à l'autre.
fn list_subtitles(volume: &Volume, item_id: &str) -> Vec<OfflineLocalSubtitleFile> {
    let Ok(dir) = safe_join(volume, &format!("media/{item_id}/subs")) else {
        return Vec::new();
    };
    // Dossier `subs` absent : `list_files` rend une liste vide, c'est le cas courant.
    let mut names = volume.files.list_files(&dir);
    names.sort_by(|a, b| js_locale_compare(a, b));
    names
        .into_iter()
        .map(|file_name| OfflineLocalSubtitleFile {
            absolute_path: volume.files.join(&[&dir, &file_name]),
            file_name,
        })
        .collect()
}

/// Ce que `item_meta` dit du titre ; tout à `None` sans ligne.
#[derive(Default)]
struct Meta {
    title: Option<String>,
    series_name: Option<String>,
    runtime_ticks: Option<i64>,
    library_id: Option<String>,
    series_id: Option<String>,
    index_number: Option<i64>,
    parent_index_number: Option<i64>,
}

/// Meilleur fichier local LISIBLE pour ce compte et ce titre.
///
/// `None` — et le fichier marqué en défaut — s'il a disparu (`missing`) ou ne
/// fait plus la taille attendue (`integrity`).
pub fn local_source(
    db: &Connection,
    volume: &Volume,
    user_id: &str,
    item_id: &str,
    now_ms: i64,
) -> DbResult<Option<OfflineLocalSource>> {
    let Some(file) = complete_file_for_item(db, user_id, item_id)? else {
        return Ok(None);
    };

    // Un chemin refusé et un fichier absent se disent pareil : `missing`.
    let located = safe_join(volume, &file.rel_path)
        .ok()
        .and_then(|path| volume.files.size(&path).map(|size| (path, size)));
    let Some((absolute_path, size)) = located else {
        set_status(db, file.id, OfflineStatus::Error, Some("missing"), now_ms)?;
        return Ok(None);
    };
    // L'Allégé n'y est pas soumis : la taille d'un transcodage n'est pas connue d'avance.
    let announced = file.expected_size.filter(|expected| *expected > 0);
    if file.variant == OfflineVariant::Original && announced.is_some_and(|expected| size != expected) {
        set_status(db, file.id, OfflineStatus::Error, Some("integrity"), now_ms)?;
        return Ok(None);
    }

    let claim: Option<(i64, i64, Option<i64>)> = db
        .query_row(
            "SELECT auto_delete_after_watch, auto_delete_delay_minutes, delete_scheduled_at
             FROM claims WHERE jellyfin_user_id = ? AND file_id = ?",
            params![user_id, file.id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let state: Option<(i64, i64)> = db
        .query_row(
            "SELECT position_ticks, played FROM playback_state WHERE jellyfin_user_id = ? AND item_id = ?",
            params![user_id, item_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let meta = db
        .query_row(
            "SELECT title, series_name, runtime_ticks, library_id, series_id, index_number, parent_index_number
             FROM item_meta WHERE item_id = ?",
            params![item_id],
            |row| {
                Ok(Meta {
                    title: row.get(0)?,
                    series_name: row.get(1)?,
                    runtime_ticks: row.get(2)?,
                    library_id: row.get(3)?,
                    series_id: row.get(4)?,
                    index_number: row.get(5)?,
                    parent_index_number: row.get(6)?,
                })
            },
        )
        .optional()?
        .unwrap_or_default();

    Ok(Some(OfflineLocalSource {
        file_id: file.id,
        variant: file.variant,
        absolute_path,
        subtitle_files: list_subtitles(volume, item_id),
        position_ticks: state.map_or(0, |(position, _)| position),
        played: state.is_some_and(|(_, played)| played != 0),
        auto_delete_after_watch: claim.is_some_and(|(enabled, _, _)| enabled != 0),
        auto_delete_delay_minutes: claim.map_or(0, |(_, delay, _)| delay),
        delete_scheduled_at: claim.and_then(|(_, _, scheduled)| scheduled),
        title: meta.title,
        series_name: meta.series_name,
        runtime_ticks: meta.runtime_ticks,
        index_number: meta.index_number,
        parent_index_number: meta.parent_index_number,
        library_id: meta.library_id,
        series_id: meta.series_id,
        audio_stream_index: file.audio_stream_index,
    }))
}

/// Progression locale, par compte. `queue_for_sync` = lecture HORS LIGNE :
/// l'évènement rejoint la file de resynchronisation, dédupliquée au drain.
///
/// `played` ne redescend JAMAIS par cette voie — le `MAX` est délibéré : une
/// position rejouée depuis le début ne doit pas effacer le fait que l'épisode
/// a été vu.
pub fn set_playback_state(
    db: &Connection,
    user_id: &str,
    item_id: &str,
    position_ticks: i64,
    played: bool,
    queue_for_sync: bool,
    now_ms: i64,
) -> DbResult<()> {
    db.execute(
        "INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at)
         VALUES (?, ?, ?, ?, ?)
         ON CONFLICT(jellyfin_user_id, item_id) DO UPDATE SET
           position_ticks = excluded.position_ticks,
           played = MAX(playback_state.played, excluded.played),
           updated_at = excluded.updated_at",
        params![user_id, item_id, position_ticks, i64::from(played), now_ms],
    )?;

    if queue_for_sync {
        db.execute(
            "INSERT INTO report_queue (jellyfin_user_id, item_id, position_ticks, played, occurred_at_utc)
             VALUES (?, ?, ?, ?, ?)",
            params![user_id, item_id, position_ticks, i64::from(played), now_ms],
        )?;
    }
    Ok(())
}

/// Recommence un titre DÉJÀ VU : progression remise à zéro, échéance de
/// suppression annulée.
///
/// `set_playback_state` ne fait JAMAIS redescendre `played`, et la reprise
/// ignore la position d'un titre vu (il repart du début, comme chez
/// Jellyfin) : sans cette voie explicite, un re-visionnage recommencerait de
/// zéro à CHAQUE ouverture. L'échéance part avec — posée parce que le titre
/// était vu, elle ferait disparaître le fichier au milieu du re-visionnage.
/// Rien ne rejoint la file de resynchronisation : c'est un état LOCAL ;
/// Jellyfin ne dé-marque pas un épisode parce qu'on le relance, et le
/// prochain franchissement du seuil lui enverra `played`.
pub fn restart_playback(db: &Connection, user_id: &str, item_id: &str, now_ms: i64) -> DbResult<()> {
    db.execute(
        "UPDATE playback_state SET position_ticks = 0, played = 0, updated_at = ?
         WHERE jellyfin_user_id = ? AND item_id = ?",
        params![now_ms, user_id, item_id],
    )?;
    db.execute(
        "UPDATE claims SET delete_scheduled_at = NULL
         WHERE jellyfin_user_id = ?
           AND file_id IN (SELECT id FROM files WHERE item_id = ?)",
        params![user_id, item_id],
    )?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflinePendingReport {
    pub id: i64,
    pub item_id: String,
    pub position_ticks: i64,
    pub played: bool,
    pub occurred_at_utc: i64,
}

/// Rapports à resynchroniser, DÉDUPLIQUÉS : un seul par titre, le plus
/// récent. Les entrées plus anciennes du même titre seront marquées en même
/// temps que lui — voir `mark_item_synced`.
pub fn pending_reports(db: &Connection, user_id: &str) -> DbResult<Vec<OfflinePendingReport>> {
    let mut statement = db.prepare(
        "SELECT id, item_id, position_ticks, played, occurred_at_utc
         FROM report_queue AS rq
         WHERE synced = 0 AND jellyfin_user_id = ?
           AND id = (SELECT MAX(id) FROM report_queue
                     WHERE jellyfin_user_id = rq.jellyfin_user_id
                       AND item_id = rq.item_id AND synced = 0)
         ORDER BY id ASC",
    )?;
    statement
        .query_map(params![user_id], |row| {
            Ok(OfflinePendingReport {
                id: row.get(0)?,
                item_id: row.get(1)?,
                position_ticks: row.get(2)?,
                played: row.get::<_, i64>(3)? != 0,
                occurred_at_utc: row.get(4)?,
            })
        })?
        .collect()
}

/// Marque synchronisés TOUS les rapports d'un titre jusqu'à `up_to_id` inclus.
pub fn mark_item_synced(db: &Connection, user_id: &str, item_id: &str, up_to_id: i64) -> DbResult<()> {
    db.execute(
        "UPDATE report_queue SET synced = 1
         WHERE jellyfin_user_id = ? AND item_id = ? AND id <= ?",
        params![user_id, item_id, up_to_id],
    )?;
    Ok(())
}
