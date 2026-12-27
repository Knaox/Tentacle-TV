//! LES BOBINES gardées : trois octets par vignette, quelques Ko par film, dans la base de l'appareil. Un cache : il se
//! reconstruit.

use rusqlite::{OptionalExtension, params};

use crate::context::CoreContext;
use crate::storage::{DomainMigrations, Migration};

/// Au-delà, les plus anciennes partent.
const KEPT: i64 = 1_500;

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "reel",
    migrations: &[Migration {
        version: 1,
        name: "titles",
        sql: "CREATE TABLE reel_titles (
                  item TEXT PRIMARY KEY,
                  frames BLOB NOT NULL,
                  seen_at INTEGER NOT NULL
              ) STRICT;",
    }],
};

pub fn read(context: &CoreContext, item_id: &str) -> Option<Vec<[u8; 3]>> {
    let bytes: Option<Vec<u8>> = context
        .storage
        .run(|db| {
            let sql = "SELECT frames FROM reel_titles WHERE item = ?1";
            db.query_row(sql, params![item_id], |row| row.get(0)).optional()
        })
        .ok()?;
    Some(bytes?.as_chunks::<3>().0.to_vec())
}

/// Une base indisponible : le ruban se relira.
pub fn write(context: &CoreContext, item_id: &str, reel: &[[u8; 3]]) {
    let now = context.now_ms();
    let _ = context.storage.transaction(|db| {
        db.execute(
            "INSERT OR REPLACE INTO reel_titles (item, frames, seen_at) VALUES (?1, ?2, ?3)",
            params![item_id, reel.as_flattened(), now],
        )?;
        db.execute(
            "DELETE FROM reel_titles WHERE item NOT IN (SELECT item FROM reel_titles ORDER BY seen_at DESC LIMIT ?1)",
            params![KEPT],
        )?;
        Ok(())
    });
}
