//! CE QUE LE MOTEUR RELIT D'UNE LISTE OUVERTE — `useWholeLiked.ts` et les quatre lectures de `useListData.ts`, sans leurs
//! écrans.
//!
//! - L'extension ne retient jamais la page : au-delà d'un instant, la liste se montre et ses attentes la rejoignent.
//! - « Titres likés » : la première page tout de suite, les suivantes derrière, chacune annoncée.
//! - Hors ligne, ou serveur muet : ce qui est tenu reste montré ; un refus net (playlist supprimée, droit retiré) l'oublie.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::compose::{Facts, playlist_of};
use super::facts::{Source, announce, asking, drop_list, due, held, next_turn, open, order, put, watch, with_held};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::freshness::pages;
use crate::library::remote::fetch::join_all;
use crate::octave::door::{ExtensionCall, feature};
use crate::octave::lists::list_order::{MusicListPrefs, default_list_prefs, parse_list_prefs};
use crate::octave::lists::outbox_driver;
use crate::octave::net::{self, MusicCall};
use crate::octave::rows::{self, waiting};

/// Une page de likés (`WHOLE_PAGE`) ; sans tri, celle d'avant (`MUSIC_LIKED_PAGE`).
const LIKED_PAGE: u32 = 500;
const LIKED_PAGE_BEFORE: u32 = 100;
/// Le plus long que la page attend l'extension avant de se montrer sans ses attentes.
const SIDE_PATIENCE_MS: u64 = 350;
const SIDE_STEP_MS: u64 = 10;

/// Une lecture parmi celles menées de front.
type Reading<'a, T> = std::pin::Pin<Box<dyn Future<Output = T> + 'a>>;
/// Un refus net : la liste n'est plus là pour ce compte. Le reste (réseau, serveur en panne) laisse ce qui est tenu.
fn gone(code: &str) -> bool {
    matches!(
        code,
        "server_not_found" | "server_forbidden" | "octave_not_available" | "no_session"
    )
}

fn liked_page(context: &CoreContext, cursor: Option<String>) -> MusicCall {
    let ordered = feature(context, "octave.listOrder");
    MusicCall::Liked {
        cursor,
        limit: Some(json!(if ordered { LIKED_PAGE } else { LIKED_PAGE_BEFORE })),
    }
}

async fn read_titles(context: &CoreContext, key: &str) -> Result<(), Refusal> {
    let asked = asking(context, key, Source::Titles);
    let call = match playlist_of(key) {
        Some(id) => MusicCall::Playlist { id: id.to_owned() },
        None => liked_page(context, None),
    };
    match rows::music_rows(context, call).await {
        Ok(source) => {
            let cursor = source["cursor"].as_str().map(str::to_owned);
            let turn = next_turn(context);
            // Une relecture des likés déjà entiers : la suite se relit derrière, la liste ne raccourcit pas à l'écran.
            let whole = playlist_of(key).is_none() && cursor.is_some();
            let shown = held(context, key).filter(|facts| whole && facts.source["cursor"].is_null());
            put(context, key, Source::Titles, asked, |held| {
                held.turn = turn;
                if shown.is_none() {
                    held.facts.source = source.clone();
                }
            });
            if let Some(cursor) = cursor.filter(|_| playlist_of(key).is_none()) {
                let task = context.clone();
                let quiet = shown.is_some();
                context
                    .tasks
                    .spawn(async move { read_rest(&task, source, cursor, turn, quiet).await });
            }
            Ok(())
        }
        Err(refusal) if !gone(refusal.0) && held(context, key).is_some() => Ok(()),
        Err(refusal) => {
            drop_list(context, key);
            Err(refusal)
        }
    }
}

/// Une page de likés à la suite des autres.
fn add_page(whole: &mut Value, page: &Value) {
    if let (Some(all), Some(more)) = (whole["items"].as_array_mut(), page["items"].as_array()) {
        all.extend(more.iter().cloned());
    }
    if let (Some(all), Some(more)) = (whole["stats"].as_object_mut(), page["stats"].as_object()) {
        all.extend(more.iter().map(|(id, stats)| (id.clone(), stats.clone())));
    }
    whole["cursor"] = page["cursor"].clone();
}

/// La suite des likés, page après page. `quiet` : la liste entière d'avant est à l'écran, la neuve la remplace d'un coup.
async fn read_rest(context: &CoreContext, mut whole: Value, mut cursor: String, turn: u64, quiet: bool) {
    let key = crate::octave::rows::waiting::LIKED;
    loop {
        let Ok(page) = rows::music_rows(context, liked_page(context, Some(cursor.clone()))).await else {
            return;
        };
        add_page(&mut whole, &page);
        let next = page["cursor"].as_str().map(str::to_owned);
        if !quiet || next.is_none() {
            let mine = with_held(context, key, |held| {
                let mine = held.turn == turn;
                if mine {
                    held.facts.source = whole.clone();
                }
                mine
            });
            if mine != Some(true) {
                return;
            }
            announce(context, key);
        }
        match next {
            Some(next) if next != cursor => cursor = next,
            _ => return,
        }
    }
}

/// Le tri choisi ici, encore dans la file d'envoi.
async fn waiting_prefs(context: &CoreContext, key: &str) -> Option<MusicListPrefs> {
    let target = format!("prefs:{key}");
    let waiting = outbox_driver::pending(context).await;
    let queued = waiting.into_iter().find(|queued| queued["target"] == target.as_str())?;
    parse_list_prefs(&queued["write"]["prefs"])
}

/// Le tri du compte ; ce qui attend d'être envoyé l'emporte sur ce que dit le serveur.
async fn read_prefs(context: &CoreContext, key: &str) {
    let asked = asking(context, key, Source::Prefs);
    // Hors ligne, un tri gardé prouve que le serveur sait le garder : il se montre, et se change.
    let ordered = feature(context, "octave.listOrder");
    if !ordered && !crate::connectivity::offline_now(context) {
        put(context, key, Source::Prefs, asked, |held| held.facts.prefs = None);
        return;
    }
    let told = net::run(context, MusicCall::ListPrefs { key: key.to_owned() }).await;
    let told = waiting_prefs(context, key).await.or_else(|| told.ok().as_ref().and_then(parse_list_prefs));
    put(context, key, Source::Prefs, asked, |held| {
        // Une lecture manquée garde le tri montré ; jamais su : celui d'office.
        let known = told.or_else(|| held.facts.prefs.take());
        held.facts.prefs = known.or_else(|| ordered.then(|| default_list_prefs(key)));
    });
}

async fn read_pending(context: &CoreContext, key: &str) {
    let asked = asking(context, key, Source::Pending);
    let list = playlist_of(key).unwrap_or(key).to_owned();
    let Ok(answer) = rows::extension_rows(context, ExtensionCall::Pending).await else {
        return;
    };
    let pending = answer["items"].as_array().cloned().unwrap_or_default();
    let owned: HashMap<String, Value> = waiting::waiting_owned(context, &list)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|own| (own.key, own.track))
        .collect();
    put(context, key, Source::Pending, asked, |held| {
        held.facts.pending = pending;
        held.facts.owned = owned;
    });
}

async fn read_enrich(context: &CoreContext, key: &str) {
    let asked = asking(context, key, Source::Enrich);
    let Some(id) = playlist_of(key).filter(|_| feature(context, "octave.enrich")) else {
        put(context, key, Source::Enrich, asked, |held| {
            held.facts.enrich = Value::Null
        });
        return;
    };
    let call = MusicCall::Enrich {
        id: id.to_owned(),
        op: "get".to_owned(),
        enabled: None,
        suggestion_id: None,
    };
    if let Ok(state) = rows::music_rows(context, call).await {
        put(context, key, Source::Enrich, asked, |held| held.facts.enrich = state);
    }
}

/// Les attentes et « Enrichir », à part : la page ne les attend qu'un instant.
fn read_side(context: &CoreContext, key: &str) {
    let (pending, enrich) = (due(context, key, Source::Pending), due(context, key, Source::Enrich));
    let free = with_held(context, key, |held| !std::mem::replace(&mut held.side, true)).unwrap_or(false);
    if !free {
        return;
    }
    if !(pending || enrich) || crate::connectivity::offline_now(context) && held(context, key).is_some() {
        with_held(context, key, |held| held.side = false);
        return;
    }
    let (task, key) = (context.clone(), key.to_owned());
    context.tasks.spawn(async move {
        let context = &task;
        let key = key.as_str();
        let mut reads: Vec<Reading<'_, ()>> = Vec::new();
        if pending {
            reads.push(Box::pin(read_pending(context, key)));
        }
        if enrich {
            reads.push(Box::pin(read_enrich(context, key)));
        }
        join_all(reads).await;
        with_held(context, key, |held| held.side = false);
    });
}

/// Ce que cette liste montrait la dernière fois (`freshness::pages`) : à l'ouverture d'Octave, sa page se peint sans attendre.
fn last_seen(context: &CoreContext, key: &str) -> Option<Facts> {
    let of = |call: &MusicCall| pages::of_call(context, "musicRows", call);
    let mut source = match playlist_of(key) {
        Some(id) => of(&MusicCall::Playlist { id: id.to_owned() })?,
        None => of(&liked_page(context, None))?,
    };
    while let Some(cursor) = source["cursor"].as_str().map(str::to_owned) {
        let Some(page) = of(&liked_page(context, Some(cursor.clone()))) else {
            break;
        };
        if page["cursor"].as_str() == Some(cursor.as_str()) {
            break;
        }
        add_page(&mut source, &page);
    }
    rows::dress_again(context, &mut source);
    let kept = |of_type: &str, call: &ExtensionCall| pages::of_call(context, of_type, call);
    let mut pending = kept("extensionRows", &ExtensionCall::Pending).unwrap_or_default();
    rows::dress_again(context, &mut pending);
    let prefs = pages::of_call(context, "music", &MusicCall::ListPrefs { key: key.to_owned() });
    Some(Facts {
        source,
        pending: pending["items"].as_array().cloned().unwrap_or_default(),
        prefs: prefs.as_ref().and_then(parse_list_prefs),
        ..Facts::default()
    })
}

/// Relit ce qui est à relire, puis rend ce qui est tenu. Jamais tenue, mais déjà vue sur cet appareil : telle qu'elle était, et
/// sa relecture suit.
pub async fn read(context: &CoreContext, key: &str) -> Result<Facts, Refusal> {
    watch(context);
    open(context, key);
    if held(context, key).is_none()
        && !crate::connectivity::offline_now(context)
        && let Some(mut seen) = last_seen(context, key)
    {
        if let Some(mine) = waiting_prefs(context, key).await {
            seen.prefs = Some(mine);
        }
        with_held(context, key, |held| held.facts = seen.clone());
        let (task, key) = (context.clone(), key.to_owned());
        context.tasks.spawn(async move {
            // Refusée pour de bon, elle n'est plus tenue : la page le redemande, et le dit.
            let _ = refresh(&task, &key).await;
            announce(&task, &key);
        });
        return Ok(seen);
    }
    refresh(context, key).await
}

async fn refresh(context: &CoreContext, key: &str) -> Result<Facts, Refusal> {
    net::capabilities_ready(context).await;
    let first = held(context, key).is_none();
    let before = held(context, key).map(|facts| (facts.pending, facts.enrich));
    read_side(context, key);
    let mut reads: Vec<Reading<'_, Result<(), Refusal>>> = Vec::new();
    if due(context, key, Source::Titles) {
        reads.push(Box::pin(read_titles(context, key)));
    }
    if due(context, key, Source::Prefs) {
        reads.push(Box::pin(async move {
            read_prefs(context, key).await;
            Ok(())
        }));
    }
    for told in join_all(reads).await {
        told?;
    }
    let side = |context: &CoreContext| with_held(context, key, |held| held.side).unwrap_or(false);
    let mut waited = 0;
    while side(context) && waited < SIDE_PATIENCE_MS {
        context.timers.wait(SIDE_STEP_MS).await;
        waited += SIDE_STEP_MS;
    }
    if side(context) {
        let (task, key) = (context.clone(), key.to_owned());
        let before = before.unwrap_or_default();
        context.tasks.spawn(async move {
            while with_held(&task, &key, |held| held.side).unwrap_or(false) {
                task.timers.wait(SIDE_STEP_MS * 10).await;
            }
            // Elle répond après coup : la page se recompose, sans rien redemander.
            if held(&task, &key).is_some_and(|facts| first || (facts.pending, facts.enrich) != before) {
                announce(&task, &key);
            }
        });
    }
    held(context, key).ok_or(Refusal("unreachable"))
}

/// La préférence choisie ici : à l'image tout de suite, puis confiée à la file d'envoi. `base` : les clés montrées avant un
/// glisser.
pub async fn keep_prefs(
    context: &CoreContext,
    key: &str,
    prefs: MusicListPrefs,
    base: Option<Vec<String>>,
) -> Result<(), Refusal> {
    let write = json!({ "kind": "listPrefs", "key": key, "prefs": prefs, "base": base });
    order(context, key, prefs);
    outbox_driver::send(context, &write).await
}
