//! LIRE UNE RECHERCHE : la bibliothèque et l'extension partent ensemble, aucune n'attend l'autre. L'extension rend ses pages
//! par curseur, au plus `MAX_PAGES` (une recherche entière) ; ce que la bibliothèque a parmi elles est connu avant qu'une page
//! ne se montre : rien ne bascule sous les yeux.

use serde_json::{Value, json};

use super::pages::Pages;
use super::run::Run;
use super::{advance, link, moods, reveal, with_run};
use crate::context::CoreContext;
use crate::octave::door::ExtensionCall;
use crate::octave::extension::browse::MIN_QUERY;
use crate::octave::extension::music_extension;
use crate::octave::extension::provider::read_extension;
use crate::octave::extension::requests::prefetch;
use crate::octave::js;
use crate::octave::keys::normalize_mbid;
use crate::octave::net::{self, MusicCall};
use crate::octave::rows;

const LIMIT: u32 = 20;
/// Un curseur rend la page courante toutes les 8 s tant que l'extension travaille (45 s au plus), plus ses révisions.
const MAX_PAGES: usize = 16;

/// La frappe normalisée : « Kevin  » et « kevin » sont la même recherche dans la bibliothèque.
pub(super) fn library_text(q: &str) -> String {
    let words = q.split(crate::text::is_js_whitespace).filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join(" ").to_lowercase()
}

fn asked(context: &CoreContext, id: u32) -> Option<(String, String)> {
    with_run(context, id, |run| (run.q.clone(), run.lang.clone()))
}

/// Une recherche neuve : tout part, ou d'abord le titre que nomme un lien partagé.
pub(super) fn start(context: &CoreContext, id: u32) {
    let Some((q, lang)) = asked(context, id) else { return };
    let task = context.clone();
    if let Some(found) = link::find(&q) {
        context.tasks.spawn(async move {
            let named = link::named(&task, &q, &found).await;
            // Les recherches récentes gardent le titre, jamais le lien.
            if let Some(title) = &named {
                super::history::remember_query(&task, title).await;
                crate::freshness::stale::say_changed(&task, &[crate::freshness::Subject::MusicSearches]);
            }
            with_run(&task, id, |run| {
                run.link = Some(if named.is_some() { "reading" } else { "failed" });
                run.named = named;
            });
            advance(&task, id);
        });
        return;
    }
    let late = context.clone();
    context.timers.after(reveal::REVEAL_CAP_MS, move || {
        with_run(&late, id, |run| run.late = true);
        advance(&late, id);
    });
    context.tasks.spawn(async move {
        let Some(provider) = music_extension(&task).await else {
            return;
        };
        let named = moods::named_by(&q, &moods::known(&task, &provider, &lang).await);
        let mut named = Value::Array(named);
        rows::dressed(&task, &mut named);
        if let Value::Array(named) = named
            && !named.is_empty()
        {
            with_run(&task, id, |run| run.moods = named);
            advance(&task, id);
        }
    });
    again(context, id);
}

/// Relire derrière ce qui se montre : une rangée montrée garde sa place.
pub(super) fn again(context: &CoreContext, id: u32) {
    let task = context.clone();
    context.tasks.spawn(async move { library(&task, id).await });
    let task = context.clone();
    context.tasks.spawn(async move { external(&task, id).await });
    let kinds = with_run(context, id, |run| run.kinds.keys().copied().collect::<Vec<_>>());
    for name in kinds.unwrap_or_default() {
        kind(context, id, name);
    }
}

async fn library(context: &CoreContext, id: u32) {
    let Some((q, _)) = asked(context, id) else { return };
    let call = MusicCall::Search {
        q: library_text(&q),
        limit: json!(LIMIT),
    };
    let told = rows::music_rows(context, call).await;
    with_run(context, id, |run| match told {
        Ok(answer) => run.library = Some(answer),
        // Refusée : la recherche se montre sans elle ; une relecture refusée garde ce qui était là.
        Err(_) => {
            run.library.get_or_insert(Value::Null);
        }
    });
    advance(context, id);
}

/// Où ranger les pages d'une lecture : la recherche entière, ou une seule sorte.
fn pages_of<'a>(run: &'a mut Run, kind: Option<&'static str>) -> Option<&'a mut Pages> {
    match kind {
        None => Some(&mut run.external),
        Some(kind) => run.kinds.get_mut(kind),
    }
}

/// Lit les pages de l'extension, l'une après l'autre. À la première lecture chacune se montre dès qu'elle est sûre ; à une
/// relecture, ce qui était là reste jusqu'à la dernière.
async fn extension_pages(context: &CoreContext, id: u32, kind: Option<&'static str>) {
    let Some((q, _)) = asked(context, id) else { return };
    let put = |change: &dyn Fn(&mut Pages)| {
        with_run(context, id, |run| pages_of(run, kind).map(change));
        advance(context, id);
    };
    let provider = read_extension(context).await.ok().flatten();
    let serves = provider.is_some_and(|provider| match kind {
        None => true,
        Some(kind) => provider
            .music
            .get("searchKinds")
            .and_then(Value::as_array)
            .is_some_and(|kinds| kinds.iter().any(|declared| declared == kind)),
    });
    if !serves {
        return put(&|pages| pages.available = Some(false));
    }
    // Une frappe trop courte ne se cherche pas ailleurs.
    if js::utf16_len(&q) < MIN_QUERY {
        return put(&|pages| {
            pages.available = Some(true);
            pages.complete = true;
        });
    }
    let first = with_run(context, id, |run| {
        let pages = pages_of(run, kind)?;
        pages.available = Some(true);
        Some(pages.pages.is_empty())
    });
    let Some(first) = first.flatten() else { return };
    let mut read: Vec<Value> = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let call = ExtensionCall::Search {
            q: q.clone(),
            limit: LIMIT,
            cursor: cursor.take(),
            kind: kind.map(str::to_owned),
        };
        let page = match rows::extension_rows(context, call).await {
            Ok(page) => page,
            Err(_) => return put(&|pages| pages.failed = first || pages.failed),
        };
        if page.is_null() {
            return put(&|pages| pages.complete = true);
        }
        if kind.is_none() {
            check(context, id, &page).await;
        }
        cursor = page["cursor"]
            .as_str()
            .filter(|_| page["complete"] != true)
            .map(str::to_owned);
        read.push(page);
        let last = cursor.is_none() || read.len() >= MAX_PAGES;
        if first || last {
            let done = read.last().is_some_and(|page| page["complete"] == true) || cursor.is_none();
            put(&|pages| {
                pages.pages.clone_from(&read);
                pages.complete = done;
                pages.failed = false;
            });
        }
        if last || asked(context, id).is_none() {
            return;
        }
    }
}

async fn external(context: &CoreContext, id: u32) {
    extension_pages(context, id, None).await;
}

/// La liste d'une seule sorte, si l'extension la sert à part.
pub(super) fn kind(context: &CoreContext, id: u32, kind: &'static str) {
    let task = context.clone();
    context
        .tasks
        .spawn(async move { extension_pages(&task, id, Some(kind)).await });
}

/// Ce que la bibliothèque a parmi ces titres (l'index entier, par MBID) : connu avant que la page ne se montre.
async fn check(context: &CoreContext, id: u32, page: &Value) {
    let recordings = with_run(context, id, |run| run.unchecked(page)).unwrap_or_default();
    if recordings.is_empty() {
        return;
    }
    let Ok(told) = net::run(context, MusicCall::ByMbid { recordings }).await else {
        return;
    };
    let matches = told["matches"].as_array().into_iter().flatten();
    let known: Vec<String> = matches.filter_map(|one| normalize_mbid(&one["recording"])).collect();
    with_run(context, id, |run| run.known.extend(known));
}

/// Les premiers titres d'une extension : elle les prépare, le premier appui n'attend pas.
pub(super) fn announce(context: &CoreContext, ids: Vec<String>) {
    let task = context.clone();
    context.tasks.spawn(async move {
        if let Some(provider) = music_extension(&task).await {
            prefetch(&task, &provider, &ids, "results").await;
        }
    });
}
