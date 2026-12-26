//! LA FILE des rapports à renvoyer au serveur au retour en ligne (`report_queue`).
//!
//! Une ligne dit ce que l'appareil a fait d'un titre pendant que le serveur ne l'entendait pas :
//! une position (arrêt partiel), « vu » (fin de lecture, ou le geste « Marquer comme vu »), ou —
//! depuis le palier v12 — un « NON VU » EXPLICITE (`unplayed`, le geste « Marquer comme non vu »),
//! que le drain rejoue comme le geste d'en ligne. L'identifiant peut être celui d'une SAISON ou
//! d'une SÉRIE (le geste « Saison vue » hors ligne) : le drain le reconnaît à la réponse du serveur.
//!
//! Le drain ne garde que le DERNIER rapport d'un titre (`pending_reports`). Un arrêt partiel après
//! un « non vu » encore en file le PORTE donc avec lui : sinon le serveur garderait « vu ».

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::db::{DbResult, has_column};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflinePendingReport {
    pub id: i64,
    pub item_id: String,
    pub position_ticks: i64,
    pub played: bool,
    /// « Non vu » explicite (palier v12) : le serveur dé-marque le titre au retour.
    #[serde(default)]
    pub unplayed: bool,
    pub occurred_at_utc: i64,
}

/// La base porte-t-elle le « non vu » (palier v12) ? Faux seulement quand un disque plein a remis la
/// montée à plus tard (`opening`) : le « non vu » reste alors local, comme avant ce palier.
fn knows_unplayed(db: &Connection) -> DbResult<bool> {
    has_column(db, "report_queue", "unplayed")
}

/// Le dernier rapport en attente de ce titre est-il un « non vu » explicite ?
fn pending_unplay(db: &Connection, user_id: &str, item_id: &str) -> DbResult<bool> {
    let unplayed: Option<i64> = db
        .query_row(
            "SELECT unplayed FROM report_queue
             WHERE jellyfin_user_id = ? AND item_id = ? AND synced = 0
             ORDER BY id DESC LIMIT 1",
            params![user_id, item_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(unplayed.is_some_and(|flag| flag != 0))
}

/// Met un rapport en file. Un arrêt partiel (`played` faux) qui suit un « non vu » explicite encore
/// en file en hérite : c'est lui que le drain gardera.
pub fn queue_report(
    db: &Connection,
    user_id: &str,
    item_id: &str,
    position_ticks: i64,
    played: bool,
    unplayed: bool,
    now_ms: i64,
) -> DbResult<()> {
    if !knows_unplayed(db)? {
        db.execute(
            "INSERT INTO report_queue (jellyfin_user_id, item_id, position_ticks, played, occurred_at_utc)
             VALUES (?, ?, ?, ?, ?)",
            params![user_id, item_id, position_ticks, i64::from(played), now_ms],
        )?;
        return Ok(());
    }
    let unplayed = !played && (unplayed || pending_unplay(db, user_id, item_id)?);
    db.execute(
        "INSERT INTO report_queue (jellyfin_user_id, item_id, position_ticks, played, unplayed, occurred_at_utc)
         VALUES (?, ?, ?, ?, ?, ?)",
        params![
            user_id,
            item_id,
            position_ticks,
            i64::from(played),
            i64::from(unplayed),
            now_ms
        ],
    )?;
    Ok(())
}

/// « Marquer comme NON VU » d'un titre gardé, hors ligne : la progression repart de zéro, l'échéance
/// d'auto-suppression tombe (posée parce que le titre était vu), et le « non vu » rejoint la file.
/// La ligne naît si l'appareil n'en avait pas.
pub fn mark_unplayed(db: &Connection, user_id: &str, item_id: &str, now_ms: i64) -> DbResult<()> {
    set_unplayed(db, user_id, item_id, now_ms)?;
    if !knows_unplayed(db)? {
        // Sans son palier, le rapport dirait « position zéro » : il ne dé-marquerait rien.
        return Ok(());
    }
    queue_report(db, user_id, item_id, 0, false, true, now_ms)
}

/// L'état LOCAL seul d'un « non vu » (sans rapport) : un épisode couvert par le geste d'une saison,
/// dont le rapport part au nom de la saison.
pub fn set_unplayed(db: &Connection, user_id: &str, item_id: &str, now_ms: i64) -> DbResult<()> {
    db.execute(
        "INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at)
         VALUES (?, ?, 0, 0, ?)
         ON CONFLICT(jellyfin_user_id, item_id) DO UPDATE SET
           position_ticks = 0, played = 0, updated_at = excluded.updated_at",
        params![user_id, item_id, now_ms],
    )?;
    db.execute(
        "UPDATE claims SET delete_scheduled_at = NULL
         WHERE jellyfin_user_id = ?
           AND file_id IN (SELECT id FROM files WHERE item_id = ?)",
        params![user_id, item_id],
    )?;
    Ok(())
}

/// Rapports à resynchroniser, DÉDUPLIQUÉS : un seul par titre, le plus
/// récent. Les entrées plus anciennes du même titre seront marquées en même
/// temps que lui — voir `mark_item_synced`.
pub fn pending_reports(db: &Connection, user_id: &str) -> DbResult<Vec<OfflinePendingReport>> {
    let unplayed = if knows_unplayed(db)? { "unplayed" } else { "0" };
    let mut statement = db.prepare(&format!(
        "SELECT id, item_id, position_ticks, played, {unplayed}, occurred_at_utc
         FROM report_queue AS rq
         WHERE synced = 0 AND jellyfin_user_id = ?
           AND id = (SELECT MAX(id) FROM report_queue
                     WHERE jellyfin_user_id = rq.jellyfin_user_id
                       AND item_id = rq.item_id AND synced = 0)
         ORDER BY id ASC",
    ))?;
    statement
        .query_map(params![user_id], |row| {
            Ok(OfflinePendingReport {
                id: row.get(0)?,
                item_id: row.get(1)?,
                position_ticks: row.get(2)?,
                played: row.get::<_, i64>(3)? != 0,
                unplayed: row.get::<_, i64>(4)? != 0,
                occurred_at_utc: row.get(5)?,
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

/// SOLDE tous les rapports en file d'un titre (vague 4M) : l'arrêt EN DIRECT d'une lecture locale,
/// que Jellyfin a pris, porte déjà sa position et son « vu » — les rejouer compterait une lecture de
/// plus. Rend vrai si une ligne attendait.
pub fn settle_item(db: &Connection, user_id: &str, item_id: &str) -> DbResult<bool> {
    let settled = db.execute(
        "UPDATE report_queue SET synced = 1
         WHERE jellyfin_user_id = ? AND item_id = ? AND synced = 0",
        params![user_id, item_id],
    )?;
    Ok(settled > 0)
}

/// Les titres qu'une lecture du serveur ne doit pas écraser : `ids`, plus les épisodes GARDÉS d'une
/// saison ou d'une série qui en fait partie (le geste d'un dossier les a changés sans rapport à eux).
pub fn with_covered_episodes(db: &Connection, ids: &HashSet<String>) -> DbResult<HashSet<String>> {
    let mut covered = ids.clone();
    if ids.is_empty() {
        return Ok(covered);
    }
    let mut statement = db.prepare("SELECT item_id, series_id, season_id FROM item_meta WHERE kind = 'episode'")?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Option<String>>(1)?,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    for row in rows {
        let (item_id, series_id, season_id) = row?;
        let inside = |folder: Option<String>| folder.is_some_and(|folder| ids.contains(&folder));
        if inside(series_id) || inside(season_id) {
            covered.insert(item_id);
        }
    }
    Ok(covered)
}
