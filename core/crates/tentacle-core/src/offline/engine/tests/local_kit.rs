//! Le banc de la lecture locale, de la purge et du rapprochement : les
//! valeurs par défaut de `core/testkit.ts` (offline-core), pour que les deux
//! suites se comparent d'un coup d'œil.

use rusqlite::{Connection, OptionalExtension, params};

use crate::offline::engine::files::FileStore;
use crate::offline::engine::rows::OfflineVariant;
use crate::offline::engine::store::{ClaimSpec, FileIdentity, claim_or_create_file};
use crate::offline::engine::testing::{MemoryFiles, ROOT};

/// Le chemin de l'Original de `item1`, celui de `spec()`.
pub const REL: &str = "media/item1/original-ms1.mkv";

/// Un claim par défaut — le `spec()` du TypeScript ; chaque test retouche ses champs.
pub fn spec() -> ClaimSpec {
    ClaimSpec {
        identity: FileIdentity {
            item_id: "item1".to_owned(),
            media_source_id: "ms1".to_owned(),
            variant: OfflineVariant::Original,
            preset: None,
        },
        user_id: "u".to_owned(),
        rel_path: REL.to_owned(),
        expected_size: Some(4),
        auto_delete_after_watch: false,
        now_ms: 1_000,
    }
}

/// L'Allégé 720p du même titre.
pub fn light_spec() -> ClaimSpec {
    let mut spec = spec();
    spec.identity.variant = OfflineVariant::Light;
    spec.identity.preset = Some("p720".to_owned());
    spec.rel_path = "media/item1/light-ms1-p720.mp4".to_owned();
    spec
}

/// Pose le claim (et le fichier, au besoin) ; rend l'identifiant du fichier.
pub fn claim(db: &Connection, spec: &ClaimSpec) -> i64 {
    claim_or_create_file(db, spec).expect("la mise en file passe").file_id
}

/// Un Original COMPLET de `size` octets attendus (`seedComplete`).
pub fn seed_complete(db: &Connection, size: i64) -> i64 {
    let mut spec = spec();
    spec.expected_size = Some(size);
    let file = claim(db, &spec);
    db.execute(
        "UPDATE files SET status = 'complete', bytes_done = ? WHERE id = ?",
        params![size, file],
    )
    .expect("le fichier passe complet");
    file
}

/// Écrit un faux média sous la racine (`writeMedia`).
pub fn write_media(files: &MemoryFiles, rel: &str, content: &str) {
    files
        .write_bytes(&format!("{ROOT}/{rel}"), content.as_bytes())
        .expect("le média s'écrit");
}

/// Bascule et délai d'auto-suppression d'un claim — le `setAutoDelete` de
/// `listing.ts`, recopié pour le banc seulement (son portage appartient à un
/// autre lot) : OFF remet tout à zéro, ON rebase une échéance déjà posée, ON
/// sur un titre déjà vu planifie depuis maintenant.
pub fn set_auto_delete(db: &Connection, user: &str, file: i64, enabled: bool, delay_minutes: i64, now_ms: i64) {
    if !enabled {
        db.execute(
            "UPDATE claims SET auto_delete_after_watch = 0, auto_delete_delay_minutes = 0,
                    delete_scheduled_at = NULL
             WHERE jellyfin_user_id = ? AND file_id = ?",
            params![user, file],
        )
        .expect("réglage");
        return;
    }
    let delay = delay_minutes.max(0);
    let current: Option<(Option<i64>, i64, String)> = db
        .query_row(
            "SELECT c.delete_scheduled_at, c.auto_delete_delay_minutes, f.item_id
             FROM claims c JOIN files f ON f.id = c.file_id
             WHERE c.jellyfin_user_id = ? AND c.file_id = ?",
            params![user, file],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .expect("lecture");
    let Some((scheduled, old_delay, item_id)) = current else {
        return;
    };
    let new_scheduled = match scheduled {
        Some(scheduled) => Some(scheduled - old_delay * 60 + delay * 60),
        None => {
            let played: Option<i64> = db
                .query_row(
                    "SELECT played FROM playback_state WHERE jellyfin_user_id = ? AND item_id = ?",
                    params![user, item_id],
                    |row| row.get(0),
                )
                .optional()
                .expect("lecture");
            played
                .is_some_and(|played| played != 0)
                .then(|| now_ms.div_euclid(1_000) + delay * 60)
        }
    };
    db.execute(
        "UPDATE claims SET auto_delete_after_watch = 1, auto_delete_delay_minutes = ?,
                delete_scheduled_at = ?
         WHERE jellyfin_user_id = ? AND file_id = ?",
        params![delay, new_scheduled, user, file],
    )
    .expect("réglage");
}

/// Nombre de lignes d'une table (`countRows`).
pub fn count_rows(db: &Connection, table: &str) -> i64 {
    db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0))
        .expect("compte")
}
