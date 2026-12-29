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
//! UNE MISE À JOUR DE L'APP ne montre jamais une forme d'avant. Une LISTE suit le contrat du serveur, qui ne fait qu'ajouter :
//! elle se garde, et se rhabille à chaque lecture (`octave::rows`). Une VUE composée ici a la forme du build qui l'a écrite :
//! un autre build ne la relit pas, elle se recompose à partir des listes. Tant que l'app n'a pas dit son build, aucune.
//!
//! Le bureau n'y passe pas : il demande par la porte typée, et garde ses pages à lui (`session::launch_mirror`).

use rusqlite::{OptionalExtension, params};
use serde_json::{Map, Value};

use super::key::IntentKey;
use super::launch::{LaunchKept, data_of};
pub(crate) use super::pages_lists::{any, drop_list, seen_list};
use super::pages_shelf::{Page, tidy, write};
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
pub(super) fn owner(context: &CoreContext) -> Option<String> {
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

/// La même question, quel que soit l'ordre de ses champs, un champ vide valant un champ absent. Le curseur `""` d'une première
/// page, c'est pas de curseur. PUR.
pub(super) fn question_of(intent: &Value) -> String {
    fn arranged(value: &Value) -> Value {
        match value {
            Value::Object(fields) => {
                let mut names: Vec<&String> = fields.keys().collect();
                names.sort();
                let empty = |name: &str| fields[name].is_null() || (name == "cursor" && fields[name] == "");
                let told = names.into_iter().filter(|name| !empty(name));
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

/// Le build de l'app qui lit et écrit ces pages ; `None` : elle ne l'a pas encore dit.
#[derive(Default)]
struct Build(Option<String>);

/// L'app dit son build, avant de demander ses pages.
pub(super) fn opened_by(context: &CoreContext, build: String) {
    context.with_state(|told: &mut Build| told.0 = Some(build));
}

/// Vide : elle ne l'a pas dit, seules les listes se lisent.
pub(super) fn current_build(context: &CoreContext) -> String {
    context.read_state(|told: &Build| told.0.clone()).unwrap_or_default()
}

fn is_list(intent: &Value) -> bool {
    intent["type"].as_str().is_some_and(|name| KEPT_BY_ROWS.contains(&name))
}

/// Sous quel build cette réponse se range ; `None` : une vue, et l'app n'a pas dit le sien.
fn build_of(context: &CoreContext, intent: &Value) -> Option<String> {
    // L'état de la musique et le tri d'une liste sont au contrat du serveur, comme les listes.
    if is_list(intent) || intent["type"] == "music" {
        return Some(String::new());
    }
    context.read_state(|told: &Build| told.0.clone())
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
    if let Some(body) = data_of(reply).filter(|_| !is_list(&intent)) {
        keep_answer(context, &intent, body);
    }
}

pub(super) fn keep_answer(context: &CoreContext, intent: &Value, body: &str) {
    let (Some(keeping), Some(owner)) = (keeping_of(intent), owner(context)) else {
        return;
    };
    let Some(build) = build_of(context, intent).filter(|_| worth_keeping(body, keeping)) else {
        return;
    };
    let now = context.now_ms();
    let page = Page {
        owner: &owner,
        question: &question_of(intent),
        intent: &intent.to_string(),
        body,
        build: &build,
        saved_at: now,
        used_at: now,
    };
    let _ = write(&context.storage, &page);
    let _ = tidy(&context.storage, &owner, now);
}

/// La dernière réponse gardée de cette question, si elle se montre encore.
fn answer(context: &CoreContext, intent: &Value) -> Option<String> {
    let keeping = keeping_of(intent)?;
    let (owner, question, now) = (owner(context)?, question_of(intent), context.now_ms());
    let build = build_of(context, intent)?;
    let read = "SELECT body, saved_at FROM pages_kept WHERE owner = ?1 AND question = ?2 AND build = ?3";
    let kept: Option<(String, i64)> = context
        .storage
        .run(|db| {
            let row = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?));
            db.query_row(read, params![owner, question, build], row).optional()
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
    // Une liste se rhabille : `octave::rows` la rend lui-même.
    if is_list(&intent) {
        return None;
    }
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

/// Garde une réponse que le moteur a demandée de lui-même, ou pour une vue qu'il compose. Hors ligne, ce n'est pas le serveur.
pub(crate) fn keep_call(context: &CoreContext, of_type: &str, call: &impl serde::Serialize, answer: &Value) {
    if crate::connectivity::offline_now(context) {
        return;
    }
    if let Some(intent) = intent_of(of_type, call) {
        keep_answer(context, &intent, &answer.to_string());
    }
}

/// Toutes les pages gardées de cette séance qui se montrent encore, les dernières servies d'abord.
pub fn kept(context: &CoreContext) -> Result<Vec<LaunchKept>, Refusal> {
    let Some(owner) = owner(context) else {
        return Ok(Vec::new());
    };
    let now = context.now_ms();
    let build = current_build(context);
    let rows: Vec<(String, String, i64)> = context
        .storage
        .run(|db| {
            let sql = "SELECT intent, body, saved_at FROM pages_kept WHERE owner = ?1 AND build IN ('', ?2)
                       ORDER BY used_at DESC, question";
            let row = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?, row.get(2)?));
            db.prepare(sql)?.query_map(params![owner, build], row)?.collect()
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
        let mut data = serde_json::from_str(&body).ok()?;
        // Ce qu'une rangée porte aujourd'hui, une liste gardée par une app d'avant ne l'avait pas.
        if is_list(&intent) {
            crate::octave::rows::dress_again(context, &mut data);
        }
        Some(LaunchKept {
            intent,
            data,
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

#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;
