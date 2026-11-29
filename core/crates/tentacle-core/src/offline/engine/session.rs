//! Cache de session hors ligne — profil et droits PAR compte, SANS aucun
//! secret.
//!
//! Portage de `core/session.ts` (offline-core). Durée de vie de 30 jours
//! GLISSANTS : chaque écriture, faite à chaque contact réussi avec le
//! serveur, repousse l'expiration. À échéance l'entrée est CONSERVÉE — on ne
//! détruit pas des données — mais signalée `expired`, et l'interface exige
//! alors une reconnexion en ligne.
//!
//! ⚠️ Les noms rendus à la page (`profileJson`, `policyJson`, `cachedAt`,
//! `expiresAt`, `expired`) sont ceux d'aujourd'hui : ils ne se renomment pas.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::db::DbResult;

/// 30 jours en millisecondes.
pub const SESSION_TTL_MS: i64 = 30 * 24 * 60 * 60 * 1000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineCachedSession {
    pub profile_json: String,
    pub policy_json: Option<String>,
    pub cached_at: i64,
    pub expires_at: i64,
    pub expired: bool,
}

pub fn get(db: &Connection, user_id: &str, now_ms: i64) -> DbResult<Option<OfflineCachedSession>> {
    db.query_row(
        "SELECT profile_json, policy_json, cached_at, expires_at
       FROM session_cache WHERE jellyfin_user_id = ?",
        params![user_id],
        |row| {
            let expires_at: i64 = row.get("expires_at")?;
            Ok(OfflineCachedSession {
                profile_json: row.get("profile_json")?,
                policy_json: row.get("policy_json")?,
                cached_at: row.get("cached_at")?,
                expires_at,
                expired: now_ms > expires_at,
            })
        },
    )
    .optional()
}

/// Écriture glissante.
///
/// `policy_json = None` CONSERVE les droits déjà en cache : le profil et les
/// droits sont rafraîchis par des chemins différents, et une écriture de
/// profil ne doit pas effacer des droits connus.
pub fn set(db: &Connection, user_id: &str, profile_json: &str, policy_json: Option<&str>, now_ms: i64) -> DbResult<()> {
    db.execute(
        "INSERT INTO session_cache (jellyfin_user_id, profile_json, policy_json, cached_at, expires_at)
     VALUES (?, ?, ?, ?, ?)
     ON CONFLICT(jellyfin_user_id) DO UPDATE SET
       profile_json = excluded.profile_json,
       policy_json  = COALESCE(excluded.policy_json, session_cache.policy_json),
       cached_at    = excluded.cached_at,
       expires_at   = excluded.expires_at",
        params![
            user_id,
            profile_json,
            policy_json,
            now_ms,
            now_ms.saturating_add(SESSION_TTL_MS)
        ],
    )?;
    Ok(())
}

pub fn clear(db: &Connection, user_id: &str) -> DbResult<()> {
    db.execute("DELETE FROM session_cache WHERE jellyfin_user_id = ?", params![user_id])?;
    Ok(())
}
