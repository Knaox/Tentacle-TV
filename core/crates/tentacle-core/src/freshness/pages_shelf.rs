//! LA PLACE DES PAGES GARDÉES (`pages.rs`) : leur table, et ce qui part quand elle manque.

use rusqlite::params;

use super::pages::{Keeping, keeping_of};
use crate::storage::{DomainMigrations, Migration, Storage, StorageError};

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "pages",
    migrations: &[
        Migration {
            version: 1,
            name: "kept",
            // `question` : l'intention, ses champs rangés, sans les vides ; `intent` : telle qu'elle a été posée.
            sql: "CREATE TABLE pages_kept (
                  owner TEXT NOT NULL,
                  question TEXT NOT NULL,
                  intent TEXT NOT NULL,
                  body TEXT NOT NULL,
                  bytes INTEGER NOT NULL,
                  saved_at INTEGER NOT NULL,
                  used_at INTEGER NOT NULL,
                  PRIMARY KEY (owner, question)
              ) STRICT;",
        },
        Migration {
            version: 2,
            name: "build",
            // Le build de l'app qui a écrit une vue composée ; vide : une liste, qui suit le contrat du serveur.
            sql: "ALTER TABLE pages_kept ADD COLUMN build TEXT NOT NULL DEFAULT '';",
        },
    ],
};

/// Une page peut être là deux fois : sa liste, telle que le serveur la rend, et la vue composée ici pour l'écran.
pub const MAX_PAGES: usize = 300;
pub const MAX_BYTES: i64 = 12 * 1024 * 1024;
pub const MAX_OWNERS: usize = 4;
/// Une page gardée, sans son contenu : de quoi faire le ménage.
#[derive(Clone, Debug)]
pub(super) struct Shelved {
    pub question: String,
    pub bytes: i64,
    pub saved_at: i64,
    pub used_at: i64,
}

fn keeping_of_question(question: &str) -> Option<Keeping> {
    keeping_of(&serde_json::from_str(question).ok()?)
}

pub(super) struct Page<'a> {
    pub owner: &'a str,
    pub question: &'a str,
    pub intent: &'a str,
    pub body: &'a str,
    /// Le build de l'app, pour une vue composée ; vide pour une liste.
    pub build: &'a str,
    pub saved_at: i64,
    pub used_at: i64,
}

pub(super) fn write(storage: &Storage, page: &Page<'_>) -> Result<(), StorageError> {
    let Page {
        owner,
        question,
        intent,
        body,
        build,
        saved_at,
        used_at,
    } = page;
    storage.run(|db| {
        // La même réponse qu'hier : seules ses dates avancent, son contenu ne se réécrit pas.
        let same = db.execute(
            "UPDATE pages_kept SET saved_at = ?4, used_at = ?5
             WHERE owner = ?1 AND question = ?2 AND body = ?3 AND build = ?6",
            params![owner, question, body, saved_at, used_at, build],
        )?;
        if same == 0 {
            db.execute(
                "INSERT OR REPLACE INTO pages_kept (owner, question, intent, body, bytes, saved_at, used_at, build)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    owner,
                    question,
                    intent,
                    body,
                    body.len() as i64,
                    saved_at,
                    used_at,
                    build
                ],
            )?;
        }
        Ok(())
    })
}

/// Ce qui ne tient plus dans les bornes d'une séance : ce qui est passé d'âge, puis les moins récemment servies, celles sans
/// limite d'âge en dernier. PUR.
pub(super) fn to_drop(shelved: Vec<Shelved>, now: i64) -> Vec<String> {
    let mut drop = Vec::new();
    let mut left: Vec<(bool, Shelved)> = Vec::new();
    for page in shelved {
        match keeping_of_question(&page.question) {
            Some(keeping) if !keeping.over(page.saved_at, now) => left.push((keeping == Keeping::Always, page)),
            _ => drop.push(page.question),
        }
    }
    left.sort_by(|(a_always, a), (b_always, b)| b_always.cmp(a_always).then(b.used_at.cmp(&a.used_at)));
    let mut bytes = 0;
    for (rank, (_, page)) in left.into_iter().enumerate() {
        bytes += page.bytes;
        if rank >= MAX_PAGES || bytes > MAX_BYTES {
            drop.push(page.question);
        }
    }
    drop
}

/// Remet la séance dans ses bornes, et n'en garde que quelques-unes sur l'appareil.
pub(super) fn tidy(storage: &Storage, owner: &str, now: i64) -> Result<(), StorageError> {
    let shelved: Vec<Shelved> = storage.run(|db| {
        let mut wanted = db.prepare("SELECT question, bytes, saved_at, used_at FROM pages_kept WHERE owner = ?1")?;
        let page = |row: &rusqlite::Row<'_>| {
            Ok(Shelved {
                question: row.get(0)?,
                bytes: row.get(1)?,
                saved_at: row.get(2)?,
                used_at: row.get(3)?,
            })
        };
        wanted.query_map(params![owner], page)?.collect()
    })?;
    let drop = to_drop(shelved, now);
    storage.transaction(|db| {
        for question in &drop {
            db.execute(
                "DELETE FROM pages_kept WHERE owner = ?1 AND question = ?2",
                params![owner, question],
            )?;
        }
        db.execute(
            "DELETE FROM pages_kept WHERE owner <> ?1 AND owner NOT IN
                 (SELECT owner FROM pages_kept WHERE owner <> ?1 GROUP BY owner ORDER BY max(used_at) DESC LIMIT ?2)",
            params![owner, MAX_OWNERS as i64 - 1],
        )?;
        Ok(())
    })
}
