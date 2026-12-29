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
//! - bornes par séance : 300 pages, 12 Mo (une liste et la vue qui la montre comptent chacune) ; au plus quatre séances, les dernières servies (`pages_shelf`). La déconnexion
//!   efface la sienne.
//!
//! Le bureau n'y passe pas : il demande par la porte typée, et garde ses pages à lui (`session::launch_mirror`).

use std::collections::BTreeSet;

use rusqlite::{OptionalExtension, params};
use serde_json::{Map, Value};

use super::key::IntentKey;
use super::launch::{LaunchKept, data_of};
use super::pages_shelf::{tidy, write};
use super::reads::READS;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::launch_mirror;

const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

/// Ce qui passe la porte d'un coup à l'ouverture ; au-delà, les pages les plus anciennes attendent qu'on les demande.
const SHOWN_BYTES: usize = 6 * 1024 * 1024;

/// Combien de temps la dernière réponse d'une page se garde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    Days(i64),
    /// Sans limite d'âge, et la dernière à partir quand la place manque.
    Always,
}

impl Keeping {
    pub(super) fn over(self, saved_at: i64, now: i64) -> bool {
        matches!(self, Self::Days(days) if now.saturating_sub(saved_at) > days * DAY_MS)
    }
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

/// La plupart des intentions n'en sont pas : leur texte n'est pas relu pour rien.
fn may_be_one(intent_json: &str) -> bool {
    intent_json.contains("\"octave\"")
}

/// Les listes se gardent là où elles se lisent (`octave::rows`), pour les vues composées aussi.
const KEPT_BY_ROWS: [&str; 2] = ["musicRows", "extensionRows"];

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
    let by_rows = intent["type"].as_str().is_some_and(|name| KEPT_BY_ROWS.contains(&name));
    if let Some(body) = data_of(reply).filter(|_| !by_rows) {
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

/// Cette liste n'existe plus : aucune de ses pages ne se montre encore.
pub(crate) fn drop_list(context: &CoreContext, list: &str) {
    let sql = "DELETE FROM pages_kept WHERE owner = ?1 AND (instr(question, ?2) > 0 OR instr(question, ?3) > 0)";
    let (named, keyed) = (format!("\"{list}\""), format!("\"playlist:{list}\""));
    if let Some(owner) = owner(context) {
        let _ = context.storage.run(|db| db.execute(sql, params![owner, named, keyed]));
    }
}

/// Garde une réponse que le moteur a demandée de lui-même, ou pour une vue qu'il compose. Hors ligne, ce n'est pas le serveur.
pub(crate) fn keep_call(context: &CoreContext, of_type: &str, call: &impl serde::Serialize, answer: &Value) {
    if crate::connectivity::offline_now(context) {
        return;
    }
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
    let mut left = SHOWN_BYTES;
    let fits = |(_, body, _): &(String, String, i64)| {
        left = left.saturating_sub(body.len());
        left > 0
    };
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
    Ok(rows.into_iter().take_while(fits).filter_map(shown).collect())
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
