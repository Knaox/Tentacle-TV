//! Auto-suppression DIFFÉRÉE des titres vus.
//!
//! Portage de `core/purge.ts` (offline-core). Deux moments : l'échéance est
//! posée quand le titre passe « vu », et la purge ramasse les échéances
//! passées. La purge tourne au démarrage du moteur — première itération
//! immédiate, donc RATTRAPAGE de ce qui est arrivé à échéance pendant que
//! l'application était fermée —, puis toutes les 60 s, et au démontage du
//! lecteur pour couvrir le délai « immédiatement ».
//!
//! Garde anti-suppression : un claim dont la lecture est active — battement
//! de moins de 60 s — est sauté. Sans elle, un re-visionnage effacerait le
//! film sous les yeux de celui qui le regarde. Le titre qui vient de se
//! terminer est explicitement exempté de cette garde : son battement est
//! frais par construction.
//!
//! ⚠️ Les échéances (`delete_scheduled_at`) sont en SECONDES, les heures du
//! moteur en millisecondes : `floor(now_ms / 1000)`, comme le TypeScript.

use rusqlite::{Connection, OptionalExtension, params};

use super::db::DbResult;
use super::files::Volume;
use super::store::delete_claim;

/// Un battement plus frais que cette fenêtre signale une lecture en cours.
const ACTIVE_PLAYBACK_MS: i64 = 60_000;

/// `Math.floor(nowMs / 1000)` — vers −∞, pas vers zéro.
fn seconds(now_ms: i64) -> i64 {
    now_ms.div_euclid(1_000)
}

/// Pose l'échéance quand le titre passe « vu ». Idempotent : ne touche jamais
/// une échéance déjà posée.
///
/// Appelée depuis l'enregistrement de progression et non depuis l'interface :
/// elle reste ainsi robuste même si la page meurt avant le démontage du lecteur.
pub fn schedule_on_played(db: &Connection, user_id: &str, item_id: &str, now_ms: i64) -> DbResult<()> {
    db.execute(
        "UPDATE claims SET delete_scheduled_at = ? + auto_delete_delay_minutes * 60
         WHERE jellyfin_user_id = ?
           AND auto_delete_after_watch = 1
           AND delete_scheduled_at IS NULL
           AND file_id IN (SELECT id FROM files WHERE item_id = ?)
           AND EXISTS (SELECT 1 FROM playback_state
                       WHERE jellyfin_user_id = ? AND item_id = ? AND played = 1)",
        params![seconds(now_ms), user_id, item_id, user_id, item_id],
    )?;
    Ok(())
}

/// Un claim arrivé à échéance.
struct DueClaim {
    user_id: String,
    file_id: i64,
    item_id: String,
}

/// Supprime les claims dont l'échéance est passée, TOUS comptes confondus.
///
/// Le fichier physique ne part qu'au dernier claim — c'est `delete_claim` qui
/// tient le compteur de références. Rend le nombre de claims purgés.
///
/// `exempt_item` : le titre qui vient de se terminer, exempté de la garde.
/// `protected_item` : le titre EN LECTURE, jamais purgé sous le lecteur, même
/// battement périmé (application restée derrière).
pub fn purge_due_claims(
    db: &Connection,
    volume: &Volume,
    now_ms: i64,
    exempt_item: Option<&str>,
    protected_item: Option<&str>,
) -> DbResult<usize> {
    let due_claims: Vec<DueClaim> = {
        let mut statement = db.prepare(
            "SELECT c.jellyfin_user_id, c.file_id, f.item_id
             FROM claims c JOIN files f ON f.id = c.file_id
             WHERE c.auto_delete_after_watch = 1
               AND c.delete_scheduled_at IS NOT NULL
               AND c.delete_scheduled_at <= ?",
        )?;
        statement
            .query_map(params![seconds(now_ms)], |row| {
                Ok(DueClaim {
                    user_id: row.get(0)?,
                    file_id: row.get(1)?,
                    item_id: row.get(2)?,
                })
            })?
            .collect::<DbResult<_>>()?
    };

    let mut purges = 0;
    for due in due_claims {
        if protected_item == Some(due.item_id.as_str()) {
            continue;
        }
        if exempt_item != Some(due.item_id.as_str()) && playback_active(db, &due.user_id, &due.item_id, now_ms)? {
            // Re-visionnage en cours : sauté, retenté au prochain tour.
            continue;
        }
        // On compte le CLAIM retiré, pas le fichier effacé : avec deux
        // comptes, le premier passage ne touche pas le disque et compte quand
        // même. Un refus (disque débranché, droits) : retenté au tour suivant.
        if delete_claim(db, volume, &due.user_id, due.file_id).is_ok() {
            purges += 1;
        }
    }
    Ok(purges)
}

fn playback_active(db: &Connection, user_id: &str, item_id: &str, now_ms: i64) -> DbResult<bool> {
    let updated_at: Option<i64> = db
        .query_row(
            "SELECT updated_at FROM playback_state WHERE jellyfin_user_id = ? AND item_id = ?",
            params![user_id, item_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(updated_at.is_some_and(|updated_at| now_ms - updated_at < ACTIVE_PLAYBACK_MS))
}
