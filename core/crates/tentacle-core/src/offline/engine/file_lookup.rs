//! Retrouver le fichier d'un titre : celui qu'on lit, et celui dont on tire
//! le `mediaSourceId`.
//!
//! Portage de `core/fileLookup.ts` (offline-core). Deux lectures seules,
//! sorties du magasin — elles servent la lecture et la réparation, pas la
//! tenue des claims.

use rusqlite::{Connection, OptionalExtension, params};

use super::db::DbResult;
use super::rows::{FILE_COLS, OfflineFile, map_file_row};

/// Meilleur fichier COMPLET revendiqué par ce compte pour ce titre.
/// Original prioritaire sur Allégé — c'est la résolution de source à la lecture.
pub fn complete_file_for_item(db: &Connection, user_id: &str, item_id: &str) -> DbResult<Option<OfflineFile>> {
    db.query_row(
        &format!(
            "SELECT {FILE_COLS} FROM files
             JOIN claims ON claims.file_id = files.id
             WHERE claims.jellyfin_user_id = ? AND files.item_id = ?
               AND files.status = 'complete'
             ORDER BY CASE files.variant WHEN 'original' THEN 0 ELSE 1 END
             LIMIT 1"
        ),
        params![user_id, item_id],
        map_file_row,
    )
    .optional()
}

/// `mediaSourceId` d'un fichier de ce titre, le plus récent. Sert à cibler le
/// manifeste trickplay, dont la clé est le `mediaSourceId` de Jellyfin.
pub fn first_media_source_id(db: &Connection, item_id: &str) -> DbResult<Option<String>> {
    db.query_row(
        "SELECT media_source_id FROM files WHERE item_id = ? ORDER BY id DESC LIMIT 1",
        params![item_id],
        |row| row.get(0),
    )
    .optional()
}
