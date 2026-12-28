//! CE QU'ON SAIT DES IMAGES déjà lues : leur peau et leur ton, dans la base de l'APPAREIL — jamais une
//! adresse (elle porte un hôte, parfois un jeton), son empreinte. Un cache : il se reconstruit. Le bureau
//! garde les siennes dans sa petite table (`theme/extract`), au même format.
use std::collections::HashSet;

use rusqlite::{OptionalExtension, params};

use super::pack::{pack_skin, pack_tone, unpack_skin, unpack_tone};
use super::{Seen, Tone, key, skin_of, tone_of};
use crate::context::CoreContext;
use crate::storage::{DomainMigrations, Migration, Storage, StorageError};

/// ⚠️ À monter avec la règle (`pick.rs`, `tone.rs`) ou le format (`pack.rs`) : ce qui était gardé s'oublie.
const RULE: i64 = 1;
/// Au-delà, la moitié la plus ancienne part.
const KEPT: i64 = 20_000;

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "appearance",
    migrations: &[Migration {
        version: 1,
        name: "pictures",
        sql: "CREATE TABLE appearance_pictures (
                  key INTEGER PRIMARY KEY,
                  rule INTEGER NOT NULL,
                  skin BLOB,
                  tone BLOB,
                  seen_at INTEGER NOT NULL
              ) STRICT;",
    }],
};

/// Les images illisibles de cette séance : au prochain lancement, on réessaie.
#[derive(Default)]
struct Blanks(HashSet<u64>);

/// Ce qu'une image a donné.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Picture {
    pub seen: Seen,
    pub tone: Option<Tone>,
}

fn read(storage: &Storage, keys: &[u64]) -> Result<Vec<Picture>, StorageError> {
    storage.run(|db| {
        let mut statement = db.prepare("SELECT skin, tone FROM appearance_pictures WHERE key = ?1 AND rule = ?2")?;
        keys.iter()
            .map(|key| {
                let row = statement
                    .query_row(params![key.cast_signed(), RULE], |row| {
                        Ok((row.get::<_, Option<Vec<u8>>>(0)?, row.get::<_, Option<Vec<u8>>>(1)?))
                    })
                    .optional()?;
                let (skin, tone) = row.unwrap_or_default();
                let skin = skin.and_then(|bytes| bytes.try_into().ok()).map(unpack_skin);
                Ok(Picture {
                    seen: skin.map_or(Seen::Unread, Seen::Skin),
                    tone: tone.and_then(|bytes| bytes.try_into().ok()).map(|b| unpack_tone(&b)),
                })
            })
            .collect()
    })
}

fn write(storage: &Storage, now_ms: i64, key: u64, picture: &Picture) -> Result<(), StorageError> {
    let skin = match picture.seen {
        Seen::Skin(skin) => Some(pack_skin(skin).to_vec()),
        _ => None,
    };
    let tone = picture.tone.as_ref().map(|tone| pack_tone(tone).to_vec());
    storage.transaction(|db| {
        db.execute(
            "INSERT OR REPLACE INTO appearance_pictures (key, rule, skin, tone, seen_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![key.cast_signed(), RULE, skin, tone, now_ms],
        )?;
        let count: i64 = db.query_row("SELECT COUNT(*) FROM appearance_pictures", [], |row| row.get(0))?;
        if count > KEPT {
            db.execute(
                "DELETE FROM appearance_pictures WHERE key IN (
                     SELECT key FROM appearance_pictures ORDER BY seen_at LIMIT ?1
                 )",
                params![count - KEPT / 2],
            )?;
        }
        Ok(())
    })
}

/// Ce qu'on sait de ces images, dans leur ordre. Une base indisponible : rien de lu, l'app donnera les pixels.
pub fn known(context: &CoreContext, urls: &[String]) -> Vec<Picture> {
    let keys: Vec<u64> = urls.iter().map(|url| key(url)).collect();
    let mut found = read(&context.storage, &keys).unwrap_or_else(|_| vec![Picture::default(); keys.len()]);
    context.read_state(|blanks: &Blanks| {
        for (picture, key) in found.iter_mut().zip(&keys) {
            if picture.seen == Seen::Unread && blanks.0.contains(key) {
                picture.seen = Seen::Blank;
            }
        }
    });
    found
}

/// La séance se ferme : ce qu'on savait de ses images part avec elle.
pub fn forget(context: &CoreContext) {
    context.with_state(|blanks: &mut Blanks| blanks.0.clear());
    let _ = (context.storage).run(|db| db.execute("DELETE FROM appearance_pictures", []).map(|_| ()));
}

/// Tire les couleurs d'une image de ses pixels réduits (`SIDE` × `SIDE`, RGBA), et les retient. Sans pixel :
/// l'image ne s'est pas lue. Rend ce qui se relira : la peau est la même à sa première image et aux suivantes.
pub fn learn(context: &CoreContext, url: &str, sample: &[[u8; 4]]) -> Picture {
    let key = key(url);
    let Some(skin) = skin_of(sample) else {
        context.with_state(|blanks: &mut Blanks| blanks.0.insert(key));
        return Picture {
            seen: Seen::Blank,
            tone: None,
        };
    };
    let picture = Picture {
        seen: Seen::Skin(unpack_skin(pack_skin(skin))),
        tone: tone_of(sample, super::SIDE).map(|tone| unpack_tone(&pack_tone(&tone))),
    };
    context.with_state(|blanks: &mut Blanks| blanks.0.remove(&key));
    let _ = write(&context.storage, context.now_ms(), key, &picture);
    picture
}
