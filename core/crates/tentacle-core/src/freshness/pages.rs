//! LES PAGES D'OCTAVE GARDÉES SUR L'APPAREIL — la dernière réponse des lectures que le tableau dit à garder (`Read::keeps`),
//! rangée par le moteur quand elle passe la porte, par séance.
//!
//! - à l'ouverture d'Octave, le client les demande d'un coup (`freshness/pages`) et chaque page se montre sans attendre, puis se
//!   rafraîchit ;
//! - HORS LIGNE, la porte les rend à la place d'un refus : une page déjà vue s'ouvre comme en ligne, dans son dernier état
//!   connu (titres likés, tri d'une liste, rubriques, albums page par page, artistes, page d'une extension) ; une vue composée
//!   ici les retrouve par `octave::rows` ;
//! - une page vit quatorze jours, une recherche trois ; les playlists, les likés, les rubriques et leur ordre, sans limite d'âge
//!   (`Keeping::Always`), et ils partent les derniers quand la place manque ;
//! - bornes par séance : `MAX_PAGES` pages, `MAX_BYTES` ; au plus `MAX_OWNERS` séances, les dernières servies. La déconnexion
//!   efface la sienne.
//!
//! Le bureau n'y passe pas : il demande par la porte typée, et garde ses pages à lui (`session::launch_mirror`).

use std::collections::BTreeSet;

use rusqlite::{OptionalExtension, params};
use serde_json::{Map, Value};

use super::key::IntentKey;
use super::launch::{LaunchKept, data_of};
use super::reads::READS;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::launch_mirror;
use crate::storage::{DomainMigrations, Migration, Storage, StorageError};

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "pages",
    migrations: &[Migration {
        version: 1,
        name: "kept",
        // `question` : l'intention, ses champs rangés, sans les vides ; `intent` : telle qu'elle a été posée.
        sql: "CREATE TABLE pages_kept (
                  owner TEXT NOT NULL,
                  question TEXT NOT NULL,
                  intent TEXT NOT NULL,
                  body TEXT NOT NULL,
                  saved_at INTEGER NOT NULL,
                  used_at INTEGER NOT NULL,
                  PRIMARY KEY (owner, question)
              ) STRICT;",
    }],
};

pub const MAX_PAGES: usize = 150;
pub const MAX_BYTES: i64 = 6 * 1024 * 1024;
pub const MAX_OWNERS: usize = 4;
const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

/// Combien de temps la dernière réponse d'une page se garde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    Days(i64),
    /// Sans limite d'âge, et la dernière à partir quand la place manque.
    Always,
}

impl Keeping {
    fn over(self, saved_at: i64, now: i64) -> bool {
        matches!(self, Self::Days(days) if now.saturating_sub(saved_at) > days * DAY_MS)
    }
}

/// Une page gardée, sans son contenu : de quoi faire le ménage.
#[derive(Clone, Debug)]
struct Shelved {
    question: String,
    bytes: i64,
    saved_at: i64,
    used_at: i64,
}

/// La séance en cours, comme l'écrit le reste du moteur (`<serveur>|<compte>`).
fn owner(context: &CoreContext) -> Option<String> {
    let view = context.session.current()?.view();
    Some(owner_name(&view.server_url, &view.user_id))
}

/// Une adresse avec ou sans barre finale, c'est la même séance.
pub(super) fn owner_name(server_url: &str, user_id: &str) -> String {
    launch_mirror::owner(server_url.trim_end_matches('/'), user_id)
}

/// Combien de temps cette question garde sa réponse ; `None` : elle ne se garde pas.
pub(super) fn keeping_of(intent: &Value) -> Option<Keeping> {
    IntentKey::of_json(intent)?.find(READS, |read| read.key)?.keeps
}

/// La même question, quel que soit l'ordre de ses champs, un champ vide valant un champ absent. PUR.
pub(super) fn question_of(intent: &Value) -> String {
    fn arranged(value: &Value) -> Value {
        match value {
            Value::Object(fields) => {
                let mut names: Vec<&String> = fields.keys().collect();
                names.sort();
                let told = names.into_iter().filter(|name| !fields[*name].is_null());
                Value::Object(
                    told.map(|name| (name.clone(), arranged(&fields[name])))
                        .collect::<Map<_, _>>(),
                )
            }
            Value::Array(items) => Value::Array(items.iter().map(arranged).collect()),
            other => other.clone(),
        }
    }
    arranged(intent).to_string()
}

fn keeping_of_question(question: &str) -> Option<Keeping> {
    keeping_of(&serde_json::from_str(question).ok()?)
}

/// La plupart des intentions n'en sont pas : leur texte n'est pas relu pour rien.
fn may_be_one(intent_json: &str) -> bool {
    intent_json.contains("\"octave\"")
}

/// Une réponse vide, ou un classement qui allait encore changer, ne se garde pas.
fn worth_keeping(body: &str, keeping: Keeping) -> bool {
    let shaped = body.starts_with('{') || body.starts_with('[');
    let provisional = matches!(keeping, Keeping::Days(SEARCH_DAYS)) && body.contains("\"provisional\":true");
    shaped && !provisional
}
pub(super) const PAGE_DAYS: i64 = 14;
pub(super) const SEARCH_DAYS: i64 = 3;

/// Garde cette réponse si l'intention est d'une page à garder. Un échec ne se dit pas : la page se relira.
pub(crate) fn keep(context: &CoreContext, intent_json: &str, reply: &str) {
    if !may_be_one(intent_json) || crate::connectivity::offline_now(context) {
        return;
    }
    let Ok(intent) = serde_json::from_str::<Value>(intent_json) else {
        return;
    };
    if let Some(body) = data_of(reply) {
        keep_answer(context, &intent, body);
    }
}

pub(super) fn keep_answer(context: &CoreContext, intent: &Value, body: &str) {
    let (Some(keeping), Some(owner)) = (keeping_of(intent), owner(context)) else {
        return;
    };
    if worth_keeping(body, keeping) {
        let now = context.now_ms();
        let question = question_of(intent);
        let _ = write(&context.storage, &owner, &question, &intent.to_string(), body, now, now);
        let _ = tidy(&context.storage, &owner, now);
    }
}

pub(super) fn write(
    storage: &Storage,
    owner: &str,
    question: &str,
    intent: &str,
    body: &str,
    saved_at: i64,
    used_at: i64,
) -> Result<(), StorageError> {
    storage.run(|db| {
        // La même réponse qu'hier : seules ses dates avancent, son contenu ne se réécrit pas.
        let same = db.execute(
            "UPDATE pages_kept SET saved_at = ?4, used_at = ?5 WHERE owner = ?1 AND question = ?2 AND body = ?3",
            params![owner, question, body, saved_at, used_at],
        )?;
        if same == 0 {
            db.execute(
                "INSERT OR REPLACE INTO pages_kept (owner, question, intent, body, saved_at, used_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![owner, question, intent, body, saved_at, used_at],
            )?;
        }
        Ok(())
    })
}

/// Ce qui ne tient plus dans les bornes d'une séance : ce qui est passé d'âge, puis les moins récemment servies, celles sans
/// limite d'âge en dernier. PUR.
fn to_drop(shelved: Vec<Shelved>, now: i64) -> Vec<String> {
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
        let mut wanted =
            db.prepare("SELECT question, length(body), saved_at, used_at FROM pages_kept WHERE owner = ?1")?;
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

/// La dernière réponse gardée de cette question, si elle se montre encore.
fn answer(context: &CoreContext, intent: &Value) -> Option<String> {
    let keeping = keeping_of(intent)?;
    let (owner, question, now) = (owner(context)?, question_of(intent), context.now_ms());
    let read = "SELECT body, saved_at FROM pages_kept WHERE owner = ?1 AND question = ?2";
    let kept: Option<(String, i64)> = context
        .storage
        .run(|db| {
            let row = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?));
            db.query_row(read, params![owner, question], row).optional()
        })
        .ok()?;
    let (body, _) = kept.filter(|(_, saved_at)| !keeping.over(*saved_at, now))?;
    let _ = context.storage.run(|db| {
        let served = "UPDATE pages_kept SET used_at = ?3 WHERE owner = ?1 AND question = ?2";
        db.execute(served, params![owner, question, now])
    });
    Some(body)
}

/// Hors ligne, la réponse de la porte à cette question ; `None` : rien de gardé, la question suit son chemin.
pub(crate) fn offline(context: &CoreContext, intent_json: &str) -> Option<String> {
    if !may_be_one(intent_json) || !crate::connectivity::offline_now(context) {
        return None;
    }
    let intent: Value = serde_json::from_str(intent_json).ok()?;
    let body = answer(context, &intent)?;
    let (domain, of_type) = (&intent["domain"], &intent["type"]);
    Some(format!(
        r#"{{"status":"ok","domain":{domain},"type":{of_type},"data":{body}}}"#
    ))
}

/// Hors ligne, la même pour une vue composée par le moteur : `call`, telle que `octave.<of_type>` l'aurait reçue.
pub(crate) fn of_call(context: &CoreContext, of_type: &str, call: &impl serde::Serialize) -> Option<Value> {
    serde_json::from_str(&answer(context, &intent_of(of_type, call)?)?).ok()
}

fn intent_of(of_type: &str, call: &impl serde::Serialize) -> Option<Value> {
    let mut intent = serde_json::to_value(call).ok()?;
    let fields = intent.as_object_mut()?;
    fields.insert("domain".to_owned(), "octave".into());
    fields.insert("type".to_owned(), of_type.into());
    Some(intent)
}

/// La page de cette liste (une playlist par son identifiant, « liked ») est-elle gardée, sous quelque vue que ce soit ? Son
/// seul tri ne suffit pas à la montrer.
pub(crate) fn seen_list(context: &CoreContext, list: &str) -> bool {
    let sql = "SELECT EXISTS (SELECT 1 FROM pages_kept WHERE owner = ?1 AND question NOT GLOB '*\"listPrefs\"*'
                   AND (instr(question, ?2) > 0 OR instr(question, ?3) > 0))";
    let (named, keyed) = (format!("\"{list}\""), format!("\"playlist:{list}\""));
    owner(context).is_some_and(|owner| {
        let found = context
            .storage
            .run(|db| db.query_row(sql, params![owner, named, keyed], |row| row.get(0)));
        found.unwrap_or(false)
    })
}

/// Garde une réponse que le moteur a demandée de lui-même.
pub(crate) fn keep_call(context: &CoreContext, of_type: &str, call: &impl serde::Serialize, answer: &Value) {
    if let Some(intent) = intent_of(of_type, call) {
        keep_answer(context, &intent, &answer.to_string());
    }
}

/// Cette séance a-t-elle des pages gardées ?
pub(crate) fn any(context: &CoreContext) -> bool {
    let sql = "SELECT EXISTS (SELECT 1 FROM pages_kept WHERE owner = ?1)";
    owner(context).is_some_and(|owner| {
        let found = context
            .storage
            .run(|db| db.query_row(sql, params![owner], |row| row.get(0)));
        found.unwrap_or(false)
    })
}

/// Toutes les pages gardées de cette séance qui se montrent encore, les dernières servies d'abord.
pub fn kept(context: &CoreContext) -> Result<Vec<LaunchKept>, Refusal> {
    let Some(owner) = owner(context) else {
        return Ok(Vec::new());
    };
    let now = context.now_ms();
    let rows: Vec<(String, String, i64)> = context
        .storage
        .run(|db| {
            let sql = "SELECT intent, body, saved_at FROM pages_kept WHERE owner = ?1 ORDER BY used_at DESC, question";
            let row = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?, row.get(2)?));
            db.prepare(sql)?.query_map(params![owner], row)?.collect()
        })
        .map_err(|error| Refusal(error.code()))?;
    let shown = |(intent, body, saved_at_ms): (String, String, i64)| {
        let intent: Value = serde_json::from_str(&intent).ok()?;
        if keeping_of(&intent)?.over(saved_at_ms, now) {
            return None;
        }
        Some(LaunchKept {
            data: serde_json::from_str(&body).ok()?,
            intent,
            saved_at_ms,
        })
    };
    Ok(rows.into_iter().filter_map(shown).collect())
}

/// Un geste d'ici vient de changer ce que montre cette vue : sa dernière réponse ne vaut plus. Hors ligne, elle se recompose
/// alors de ce que l'appareil sait, le geste en attente compris.
pub(crate) fn outdated(context: &CoreContext, of_type: &str) {
    let Some(owner) = owner(context) else { return };
    let named = format!("\"type\":\"{of_type}\"");
    let _ = context.storage.run(|db| {
        db.execute(
            "DELETE FROM pages_kept WHERE owner = ?1 AND instr(question, ?2) > 0",
            params![owner, named],
        )
    });
}

/// La séance se ferme : ses pages partent avec elle.
pub(crate) fn forget(context: &CoreContext, server_url: &str, user_id: &str) {
    let owner = owner_name(server_url, user_id);
    let _ = context
        .storage
        .run(|db| db.execute("DELETE FROM pages_kept WHERE owner = ?1", params![owner]));
}

/// Les pages d'une app d'avant, rangées sous leur séance ; une page plus récente d'ici l'emporte.
pub(super) fn adopt(context: &CoreContext, pages: Vec<super::pages_adopt::OldPage>) {
    let now = context.now_ms();
    let mine = owner(context);
    let mut owners: BTreeSet<String> = BTreeSet::new();
    for mut page in pages {
        // La séance ouverte montre ces pages tout de suite : leurs rangées prêtes, comme celles d'aujourd'hui.
        if Some(&page.owner) == mine.as_ref() && page.intent["type"] != "music" {
            crate::octave::rows::dress_again(context, &mut page.data);
        }
        let question = question_of(&page.intent);
        let known = "SELECT 1 FROM pages_kept WHERE owner = ?1 AND question = ?2 AND saved_at >= ?3";
        let newer = context.storage.run(|db| {
            db.query_row(known, params![page.owner, question, page.saved_at], |_| Ok(()))
                .optional()
        });
        if matches!(newer, Ok(None)) {
            let intent = page.intent.to_string();
            let _ = write(
                &context.storage,
                &page.owner,
                &question,
                &intent,
                &page.data.to_string(),
                page.saved_at,
                page.used_at,
            );
        }
        owners.insert(page.owner);
    }
    // La séance ouverte en dernier : c'est elle qui garde sa place.
    for owner in owners.into_iter().filter(|owner| Some(owner) != mine.as_ref()) {
        let _ = tidy(&context.storage, &owner, now);
    }
    if let Some(owner) = mine {
        let _ = tidy(&context.storage, &owner, now);
    }
}

#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;
