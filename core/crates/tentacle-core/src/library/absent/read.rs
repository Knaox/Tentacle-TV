//! LA LISTE des titres à la demande d'un compte, dans l'ordre du serveur (le dernier gardé d'abord).
//!
//! Le serveur qui déclare `watchlist.pendingTitles` rend de quoi dessiner chaque carte. Un serveur d'avant ne rend que
//! les clés (`/api/watchlist/pending`, `/api/likes/pending`) : ce que l'appareil en a retenu les complète tout de
//! suite, et le reste se cherche en fond (`resolve`) — la liste est relue quand il est trouvé.
//!
//! Une lecture manquée rend ce qu'on savait : une coupure ne vide pas la liste.

use std::collections::HashMap;

use serde_json::Value;

use super::face::{AbsentFace, AbsentTitle};
use super::{memory, resolve};
use crate::context::CoreContext;
use crate::extensions::title_gate::external_titles_allowed;
use crate::library::live::gesture::tell_list;
use crate::library::remote::account::UserList;
use crate::session::SessionMode;

/// La capacité du serveur qui rend ces titres avec de quoi les dessiner.
pub const PENDING_TITLES: &str = "watchlist.pendingTitles";

/// La première relecture d'une réponse manquée, puis le double à chaque fois ; combien de fois.
const FIRST_RETRY_MS: u64 = 3_000;
const RETRIES: u32 = 5;

/// La dernière réponse, par compte et par liste ; les lectures manquées de suite.
#[derive(Default)]
struct Answers {
    lists: HashMap<(String, UserList), Vec<AbsentTitle>>,
    misses: u32,
}

/// La racine des routes d'une liste.
pub fn root(list: UserList) -> &'static str {
    match list {
        UserList::Watchlist => "/api/watchlist",
        UserList::Favorites => "/api/likes",
    }
}

/// La langue de l'interface, telle que le serveur et les extensions l'attendent.
pub fn lang(context: &CoreContext) -> &'static str {
    match context.net.language() {
        Some(language) if language.starts_with("en") => "en",
        _ => "fr",
    }
}

fn owner(context: &CoreContext) -> Option<String> {
    let session = context.session.current()?;
    if session.mode != SessionMode::Server {
        return None;
    }
    let view = session.view();
    Some(format!("{}|{}", view.server_url, view.user_id))
}

/// Les titres d'une réponse : décrits (`{ titles: […] }`), ou leurs clés seules (`[…]`). PUR.
fn told(answer: &Value) -> Vec<AbsentTitle> {
    if let Some(keys) = answer.as_array() {
        return keys
            .iter()
            .filter_map(|key| AbsentFace::read(&serde_json::json!({ "key": key })))
            .map(|face| AbsentTitle { face, added_at: None })
            .collect();
    }
    let titles = answer.get("titles").and_then(Value::as_array);
    titles
        .into_iter()
        .flatten()
        .filter_map(|raw| {
            Some(AbsentTitle {
                face: AbsentFace::read(raw)?,
                added_at: raw.get("addedAt").and_then(Value::as_i64),
            })
        })
        .collect()
}

async fn ask(context: &CoreContext, list: UserList) -> Option<Vec<AbsentTitle>> {
    let server = context.tentacle().ok()?;
    let answer: Value = if context.capabilities.server_has(PENDING_TITLES) {
        let path = format!("{}/pending/titles", root(list));
        server.get_with(&path, &[("lang", lang(context))]).await.ok()?
    } else {
        server.get(&format!("{}/pending", root(list))).await.ok()?
    };
    Some(told(&answer))
}

/// Ce qu'on sait des titres à la demande d'une liste.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Absents {
    pub titles: Vec<AbsentTitle>,
    /// Le serveur n'a pas répondu et l'on n'en savait rien : « aucun » serait un mensonge.
    pub unread: bool,
}

/// Une lecture manquée se refait d'elle-même (un serveur qui démarre répond en quelques secondes), de moins en moins
/// souvent, puis plus du tout.
fn retry_later(context: &CoreContext, list: UserList) {
    let miss = context.with_state(|answers: &mut Answers| {
        answers.misses += 1;
        answers.misses
    });
    if miss > RETRIES {
        return;
    }
    let context = context.clone();
    context.tasks.clone().spawn(async move {
        context.timers.wait(FIRST_RETRY_MS << (miss - 1)).await;
        tell_list(&context, list);
    });
}

/// Les titres à la demande de cette liste, ceux qu'on sait écrire. Aucun sans serveur, ou sans extension qui sache
/// demander un titre.
pub async fn absent_titles(context: &CoreContext, list: UserList) -> Absents {
    let Some(owner) = owner(context) else {
        return Absents::default();
    };
    if !external_titles_allowed(context).await {
        return Absents::default();
    }
    let slot = (owner, list);
    let Some(mut titles) = ask(context, list).await else {
        retry_later(context, list);
        let known = context.read_state(|answers: &Answers| answers.lists.get(&slot).cloned());
        return Absents {
            unread: known.is_none(),
            titles: known.unwrap_or_default(),
        };
    };
    let known = memory::all(context).await;
    for title in &mut titles {
        if let Some(kept) = known.iter().find(|kept| kept.face.key == title.face.key) {
            title.face = std::mem::take(&mut title.face).completed_by(&kept.face);
            title.added_at = title.added_at.or(kept.added_at);
        }
    }
    let missing: Vec<String> = (titles.iter())
        .filter(|title| !title.face.is_named() || title.face.poster_url.is_none())
        .map(|title| title.face.key.clone())
        .collect();
    resolve::in_background(context, list, missing);
    titles.retain(|title| title.face.is_named());
    context.with_state(|answers: &mut Answers| {
        answers.misses = 0;
        answers.lists.insert(slot, titles.clone());
    });
    Absents { titles, unread: false }
}
