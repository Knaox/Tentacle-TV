//! LE MIROIR DU LANCEMENT (L-7, vague 4L : « au démarrage, sur Octave ou sur Tentacle, que ce soit
//! instantané, sans temps de chargement ») : la DERNIÈRE réponse des demandes du premier écran, gardée
//! dans la base de l'appareil, par séance. Au lancement, l'écran la montre d'un trait — le dernier
//! contenu connu, sans squelette —, puis la réponse fraîche la remplace (et la regarde).
//!
//! Le moteur décide de tout ce qui y entre :
//! - une liste FERMÉE de demandes (`admitted`) : l'accueil de Tentacle (sa page, ses rangées, les cartes de
//!   chaque rangée) et celui d'Octave — rien d'autre ne s'y écrit ;
//! - jamais une réponse lue HORS LIGNE (celle de l'appareil : la musique gardée, le Jellyfin local) — la porte
//!   (`session::handle`, `MirrorWrite`) la refuse ;
//! - par SÉANCE (`<serveur>|<compte>`, profil compris) : une autre séance n'y lit jamais rien ;
//! - une réponse de plus de `MAX_BYTES` n'y entre pas ; plus vieille que `MAX_AGE_MS`, elle ne se montre
//!   plus (le squelette d'avant, puis le réseau) ;
//! - au plus `PER_OWNER` réponses par séance (les plus anciennes partent) ; la déconnexion efface celles
//!   de la séance qui se ferme.
//!
//! Le contenu est celui que l'écran a déjà montré : des titres, des adresses d'images — aucun jeton (les
//! adresses affichables s'obtiennent du moteur à chaque lancement).

use rusqlite::{OptionalExtension, params};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::storage::{DomainMigrations, Migration, Storage, StorageError};

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "launch",
    migrations: &[Migration {
        version: 1,
        name: "mirror",
        sql: "CREATE TABLE launch_mirror (
                  owner TEXT NOT NULL,
                  slot TEXT NOT NULL,
                  body TEXT NOT NULL,
                  saved_at INTEGER NOT NULL,
                  PRIMARY KEY (owner, slot)
              ) STRICT;",
    }],
};

/// Une réponse plus grande n'entre pas au miroir (l'accueil d'un compte chargé tient en quelques dizaines
/// de Kio ; une rangée de cartes, quelques Kio).
pub const MAX_BYTES: usize = 512 * 1024;
/// Au-delà de quatorze jours, le dernier contenu connu ne se montre plus.
pub const MAX_AGE_MS: i64 = 14 * 24 * 60 * 60 * 1000;
/// Au plus autant de réponses par séance (l'accueil et ses rangées, Octave).
pub const PER_OWNER: i64 = 48;

/// Les demandes du premier écran : un nom exact, ou un préfixe suivi d'une clé (`home.row:<clé>`).
const EXACT: [&str; 3] = ["home.page", "home.rows", "octave.home"];
const KEYED: [&str; 1] = ["home.row:"];
/// La clé d'une demande à préfixe : courte, sans caractère de contrôle.
const KEY_MAX: usize = 128;

/// Une réponse de la porte (`freshness::launch`) : son nom est la question entière, en JSON. Le numéro est celui de la FORME des
/// réponses : une mise à jour de l'app qui en change une (`Read::at_launch`) le monte. Sans quoi l'app neuve dessine la réponse de
/// l'ancienne, où manque un champ, et tombe dès l'ouverture (vu le 29/12, accueil de la 1.55 sur ce que la 1.50 avait gardé).
const DOOR: &str = "door:2:";
const DOOR_MAX: usize = 1024;

/// Le nom d'une réponse de la porte, d'après la question.
pub fn door_slot(intent: &str) -> String {
    format!("{DOOR}{intent}")
}

/// Cette demande entre-t-elle au miroir ? PUR, testé.
pub fn admitted(slot: &str) -> bool {
    if let Some(intent) = slot.strip_prefix(DOOR) {
        return !intent.is_empty() && intent.len() <= DOOR_MAX;
    }
    if EXACT.contains(&slot) {
        return true;
    }
    KEYED.iter().any(|prefix| {
        slot.strip_prefix(prefix)
            .is_some_and(|key| !key.is_empty() && key.len() <= KEY_MAX && !key.chars().any(char::is_control))
    })
}

/// Une réponse gardée à `saved_at` se montre-t-elle encore à `now` ? PUR, testé.
pub fn shown(saved_at: i64, now: i64) -> bool {
    now.saturating_sub(saved_at) <= MAX_AGE_MS
}

/// L'identité d'une séance (la même que celle du miroir d'Octave : `<serveur>|<compte>`).
pub fn owner(server_url: &str, user_id: &str) -> String {
    format!("{server_url}|{user_id}")
}

/// Le dernier contenu connu de cette demande pour cette séance, s'il se montre encore.
pub fn read(storage: &Storage, owner: &str, slot: &str, now: i64) -> Result<Option<String>, StorageError> {
    if !admitted(slot) {
        return Ok(None);
    }
    let row: Option<(String, i64)> = storage.run(|db| {
        db.query_row(
            "SELECT body, saved_at FROM launch_mirror WHERE owner = ?1 AND slot = ?2",
            params![owner, slot],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
    })?;
    Ok(row.filter(|(_, saved_at)| shown(*saved_at, now)).map(|(body, _)| body))
}

/// Toutes les réponses de la porte gardées par cette séance, qui se montrent encore :
/// `(question, réponse, gardée à)`, les plus récentes d'abord.
pub fn door_slots(storage: &Storage, owner: &str, now: i64) -> Result<Vec<(String, String, i64)>, StorageError> {
    let rows: Vec<(String, String, i64)> = storage.run(|db| {
        let mut wanted = db.prepare(
            "SELECT substr(slot, ?2), body, saved_at FROM launch_mirror
             WHERE owner = ?1 AND substr(slot, 1, ?2 - 1) = ?3 ORDER BY saved_at DESC, slot",
        )?;
        let start = DOOR.len() as i64 + 1;
        wanted
            .query_map(params![owner, start, DOOR], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?
            .collect()
    })?;
    Ok(rows
        .into_iter()
        .filter(|(_, _, saved_at)| shown(*saved_at, now))
        .collect())
}

/// Garde la réponse fraîche ; `false` : elle n'entre pas (demande hors liste, trop grande).
pub fn write(storage: &Storage, owner: &str, slot: &str, body: &str, now: i64) -> Result<bool, StorageError> {
    if !admitted(slot) || body.len() > MAX_BYTES {
        return Ok(false);
    }
    storage.transaction(|db| {
        db.execute(
            "INSERT INTO launch_mirror (owner, slot, body, saved_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (owner, slot) DO UPDATE SET body = excluded.body, saved_at = excluded.saved_at",
            params![owner, slot, body, now],
        )?;
        db.execute(
            "DELETE FROM launch_mirror WHERE owner = ?1 AND slot NOT IN
                 (SELECT slot FROM launch_mirror WHERE owner = ?1 ORDER BY saved_at DESC, slot LIMIT ?2)",
            params![owner, PER_OWNER],
        )?;
        Ok(true)
    })
}

/// La séance se ferme : ce qu'elle avait montré part avec elle.
pub fn forget(storage: &Storage, owner: &str) -> Result<(), StorageError> {
    storage.run(|db| {
        db.execute("DELETE FROM launch_mirror WHERE owner = ?1", params![owner])
            .map(|_| ())
    })
}

/// Le dernier contenu connu de cette demande, pour la séance en cours (`session/mirrorRead`).
pub fn read_here(context: &CoreContext, slot: &str) -> Result<Option<String>, Refusal> {
    let Some(session) = context.session.current() else {
        return Ok(None);
    };
    let view = session.view();
    read(
        &context.storage,
        &owner(&view.server_url, &view.user_id),
        slot,
        context.now_ms(),
    )
    .map_err(|error| Refusal(error.code()))
}

/// La réponse fraîche, gardée pour la séance en cours (`session/mirrorWrite`). Hors ligne, une réponse est celle de l'appareil
/// (la musique gardée, le Jellyfin local) : jamais le dernier contenu connu du SERVEUR (L-7).
pub fn write_here(context: &CoreContext, slot: &str, body: &str) -> Result<bool, Refusal> {
    let session = context
        .session
        .current()
        .filter(|_| !crate::connectivity::offline_now(context));
    let Some(session) = session else { return Ok(false) };
    let view = session.view();
    write(
        &context.storage,
        &owner(&view.server_url, &view.user_id),
        slot,
        body,
        context.now_ms(),
    )
    .map_err(|error| Refusal(error.code()))
}

#[cfg(test)]
#[path = "launch_mirror_tests.rs"]
mod tests;
