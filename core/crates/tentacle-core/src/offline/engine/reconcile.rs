//! Rapprochement de l'état de visionnage : ce que le serveur sait d'un titre
//! gardé sur l'appareil (vu, position, date) confronté à la progression
//! locale. Dernier écrivain gagne, par date : la ligne locale ne bouge que si
//! `LastPlayedDate` est plus récente que sa propre écriture.
//!
//! Portage de `core/reconcile.ts` (offline-core). Deux règles de plus :
//! « marqué non vu » sur le web annule la date chez Jellyfin — on ne le suit
//! que si rien n'attend en file pour ce titre (sinon c'est notre lecture pas
//! encore poussée qu'on effacerait) ; et une bascule vers « vu » arme
//! l'auto-suppression comme une lecture, l'inverse la lève.
//!
//! Jamais de ligne de file créée ici : ce sont des faits du serveur.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::db::DbResult;
use super::purge::schedule_on_played;
use crate::offline::rules::js_date::js_date_parse;
use crate::offline::rules::js_json::JsValue;

/// Ce que le serveur dit d'un titre — des nombres de JavaScript, tels que lus.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineServerUserData {
    pub item_id: String,
    pub played: bool,
    pub position_ticks: f64,
    /// `LastPlayedDate` en millisecondes ; `null` = jamais vu (ou dé-marqué).
    pub last_played_at_ms: Option<f64>,
}

/// `GET Items?ids=…&enableUserData=true` (ou une liste nue) → une entrée par
/// titre lisible. Ne refuse jamais. Une date SANS fuseau (Jellyfin n'en envoie
/// pas) se lit en JavaScript dans le fuseau de l'appareil, que le cœur ne
/// connaît pas : elle est lue ici en UTC.
pub fn parse_user_data_items(raw: &JsValue) -> Vec<OfflineServerUserData> {
    parse_user_data_items_in_zone(raw, 0.0)
}

/// La même, pour un appareil dont l'heure locale avance de `local_offset_ms`
/// sur l'UTC (`-getTimezoneOffset()` en millisecondes).
pub fn parse_user_data_items_in_zone(raw: &JsValue, local_offset_ms: f64) -> Vec<OfflineServerUserData> {
    let items = match raw {
        JsValue::Array(items) => items.as_slice(),
        _ => raw.field("Items").and_then(JsValue::as_array).unwrap_or_default(),
    };
    let parse = |candidate: &JsValue| {
        let item = candidate.as_object()?;
        let item_id = item.get("Id").and_then(JsValue::as_str)?;
        let user_data = item.get("UserData").and_then(JsValue::as_object);
        let field = |key| user_data.and_then(|data| data.get(key));
        let position_ticks = field("PlaybackPositionTicks")
            .and_then(JsValue::as_number)
            .filter(|position| position.is_finite() && *position > 0.0)
            .map_or(0.0, f64::floor);
        let last_played_at_ms = field("LastPlayedDate")
            .and_then(JsValue::as_str)
            .and_then(js_date_parse)
            .map(|date| if date.local { date.ms - local_offset_ms } else { date.ms });
        Some(OfflineServerUserData {
            item_id: item_id.to_owned(),
            played: field("Played").and_then(JsValue::as_bool) == Some(true),
            position_ticks,
            last_played_at_ms,
        })
    };
    items.iter().filter_map(parse).collect()
}

/// Les titres COMPLETS revendiqués par ce compte — le lot de la lecture groupée.
pub fn complete_item_ids(db: &Connection, user_id: &str) -> DbResult<Vec<String>> {
    let mut statement = db.prepare(
        "SELECT DISTINCT files.item_id FROM files
         JOIN claims ON claims.file_id = files.id
         WHERE claims.jellyfin_user_id = ? AND files.status = 'complete'
         ORDER BY files.item_id ASC",
    )?;
    statement.query_map(params![user_id], |row| row.get(0))?.collect()
}

/// La progression d'un titre — celle de la base, ou celle qu'on va y écrire.
#[derive(Clone, Copy)]
struct LocalState {
    position_ticks: f64,
    played: bool,
    updated_at: f64,
}

/// Un nombre de JavaScript, pour une colonne ENTIÈRE. Les ticks de Jellyfin
/// (un `long`) et les dates en millisecondes sont déjà des entiers : rien ne
/// change. Hors de ce gabarit (fractionnaire, au-delà de 2^63), le TypeScript
/// laisserait un flottant dans la base ; ici la valeur est tronquée, bornée —
/// jamais un REAL dans une colonne que tout le moteur relit en entier.
#[allow(clippy::cast_possible_truncation)]
fn db_integer(value: f64) -> i64 {
    value as i64
}

/// Applique l'état du serveur quand il est plus récent que le local. Rend les
/// titres modifiés. `pending_item_ids` = les titres dont un rapport attend
/// encore d'être poussé : un « dé-marquage » du serveur ne les touche pas.
#[allow(clippy::cast_precision_loss)]
pub fn apply_server_user_data(
    db: &Connection,
    user_id: &str,
    entries: &[OfflineServerUserData],
    now_ms: i64,
    pending_item_ids: &HashSet<String>,
) -> DbResult<Vec<String>> {
    let mut read_local = db.prepare(
        "SELECT position_ticks, played, updated_at FROM playback_state WHERE jellyfin_user_id = ? AND item_id = ?",
    )?;
    // Écriture DIRECTE — pas le `MAX(played)` de `set_playback_state` : ici le serveur fait foi.
    let mut upsert = db.prepare(
        "INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at)
         VALUES (?, ?, ?, ?, ?)
         ON CONFLICT(jellyfin_user_id, item_id) DO UPDATE SET
           position_ticks = excluded.position_ticks,
           played = excluded.played,
           updated_at = excluded.updated_at",
    )?;
    let mut clear_deadline = db.prepare(
        "UPDATE claims SET delete_scheduled_at = NULL
         WHERE jellyfin_user_id = ? AND file_id IN (SELECT id FROM files WHERE item_id = ?)",
    )?;
    let now = now_ms as f64;
    let at_rest = |played| LocalState {
        position_ticks: 0.0,
        played,
        updated_at: now,
    };

    let mut changed = Vec::new();
    for entry in entries {
        let local = read_local
            .query_row(params![user_id, entry.item_id], |row| {
                Ok(LocalState {
                    position_ticks: row.get::<_, i64>(0)? as f64,
                    played: row.get::<_, i64>(1)? != 0,
                    updated_at: row.get::<_, i64>(2)? as f64,
                })
            })
            .optional()?;

        let next = match entry.last_played_at_ms {
            Some(at) => local.is_none_or(|local| at > local.updated_at).then_some(LocalState {
                position_ticks: if entry.played { 0.0 } else { entry.position_ticks },
                played: entry.played,
                updated_at: at,
            }),
            // « Vu » sans date (état importé d'un autre serveur, d'un greffon) : rien
            // ne le date, mais l'appareil n'a aucun avis à lui opposer.
            None if entry.played && local.is_none() => Some(at_rest(true)),
            // « Marquer non vu » sur le web : Jellyfin annule la date.
            None if !entry.played
                && entry.position_ticks == 0.0
                && local.is_some_and(|local| local.played)
                && !pending_item_ids.contains(&entry.item_id) =>
            {
                Some(at_rest(false))
            }
            None => None,
        };
        let Some(next) = next else { continue };
        if local.is_some_and(|local| local.position_ticks == next.position_ticks && local.played == next.played) {
            continue;
        }

        upsert.execute(params![
            user_id,
            entry.item_id,
            db_integer(next.position_ticks),
            i64::from(next.played),
            db_integer(next.updated_at)
        ])?;
        let was_played = local.is_some_and(|local| local.played);
        if !was_played && next.played {
            schedule_on_played(db, user_id, &entry.item_id, now_ms)?;
        } else if was_played && !next.played {
            clear_deadline.execute(params![user_id, entry.item_id])?;
        }
        changed.push(entry.item_id.clone());
    }
    Ok(changed)
}

/// La commande du bureau (`downloads_playback_reconcile`) : les faits du
/// serveur tels que la page les a lus, et les titres dont un rapport attend
/// encore. Rend les titres modifiés.
pub fn reconcile_playback(
    db: &Connection,
    user_id: &str,
    entries: &[OfflineServerUserData],
    pending_item_ids: &[String],
    now_ms: i64,
) -> DbResult<Vec<String>> {
    let pending: HashSet<String> = pending_item_ids.iter().cloned().collect();
    apply_server_user_data(db, user_id, entries, now_ms, &pending)
}

/// Élague la file : les rapports synchronisés d'avant `older_than_ms`, et les
/// doublons non synchronisés (seul le plus récent par titre compte au drain).
/// Rend le nombre de lignes supprimées.
pub fn prune_report_queue(db: &Connection, user_id: &str, older_than_ms: i64) -> DbResult<usize> {
    let synced = db.execute(
        "DELETE FROM report_queue WHERE jellyfin_user_id = ? AND synced = 1 AND occurred_at_utc < ?",
        params![user_id, older_than_ms],
    )?;
    let duplicates = db.execute(
        "DELETE FROM report_queue
         WHERE jellyfin_user_id = ? AND synced = 0
           AND id NOT IN (SELECT MAX(id) FROM report_queue WHERE jellyfin_user_id = ? AND synced = 0 GROUP BY item_id)",
        params![user_id, user_id],
    )?;
    Ok(synced + duplicates)
}
