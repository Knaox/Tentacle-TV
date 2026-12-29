//! La file d'envoi des ordres, TENUE par le moteur — `orderOutbox.ts` d'api-client, que le bureau pilotait de son côté
//! (constat n° 5 de l'audit d'Octave) : un tri, un glisser, l'ordre d'une rubrique se montrent tout de suite, entrent ici
//! (`tentacle_octave_order_outbox` : la file survit à la fermeture de l'app), puis partent. Sans réseau, ils attendent et se
//! REJOUENT à son retour, fusionnés avec ce que le serveur a entre-temps. Les règles pures sont dans `order_outbox` ; ici, le
//! carnet, les envois et leur ordre.
//!
//! - Par identité (serveur et compte) : jamais rejouée au nom d'un autre.
//! - Un REFUS du serveur (droit retiré, playlist supprimée, Octave absent) retire l'écriture ; un échec de transport la garde.
//!   Un 400 ne se distingue pas d'un 500 (`server_error`) : gardé, le geste suivant sur la même cible le remplace.
//! - Une cible n'a qu'un envoi en vol : un geste qui arrive pendant ce temps part après lui.
//! - Le carnet vit en mémoire dès sa première lecture : deux gestes à la fois ne s'effacent pas l'un l'autre sur le disque.

use std::collections::HashMap;

use serde_json::{Map, Value, json};

use super::list_order::MusicListPrefs;
use super::order_outbox::{
    FreshEntry, ListPrefsWrite, PlaylistOrderWrite, defer_order_write, enqueue_order_write, order_write_target,
    parse_order_queue, replay_list_prefs, replay_playlist_order, replay_shelf_order, settle_order_write,
};
use crate::connectivity::{ConnectivityEvent, offline_now};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::octave::OctaveEvent;
use crate::octave::door::signal_playlist;
use crate::octave::mode::OCTAVE_ORDER_OUTBOX_KEY as KEY;
use crate::octave::net::{self, MusicCall};
use crate::offline::rules::connectivity::OfflineConnectivityState;
use crate::session::launch_mirror::owner as owner_name;

#[derive(Default)]
struct Outbox {
    /// Le carnet, une file par identité ; `None` : pas encore relu du disque.
    book: Option<Map<String, Value>>,
    /// Une écriture du carnet est en route ; `dirty` : il a changé depuis.
    saving: bool,
    dirty: bool,
    /// Le dernier numéro donné : jamais deux fois le même, même dans la même milliseconde.
    last_seq: i64,
    /// Les cibles en vol ; `Some(merge)` : un autre envoi attend la fin de celui-ci.
    lanes: HashMap<String, Option<bool>>,
    watching: bool,
    online: Option<bool>,
}

/// Cet ordre est-il en train de partir d'ici ? (`target` : `order_write_target`)
pub(crate) fn sending(context: &CoreContext, target: &str) -> bool {
    context.read_state(|outbox: &Outbox| outbox.lanes.contains_key(target))
}

fn owner(context: &CoreContext) -> Option<String> {
    let view = context.session.current()?.view();
    Some(owner_name(&view.server_url, &view.user_id))
}

async fn load(context: &CoreContext) {
    if context.read_state(|outbox: &Outbox| outbox.book.is_some()) {
        return;
    }
    let raw = context.services.store.get(KEY).await.ok().flatten();
    let book = raw
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    context.with_state(|outbox: &mut Outbox| {
        outbox.book.get_or_insert(book);
    });
}

fn queue_in(outbox: &Outbox, owner: &str) -> Vec<Value> {
    let queue = outbox.book.as_ref().and_then(|book| book.get(owner));
    queue.map(parse_order_queue).unwrap_or_default()
}

/// Change la file en mémoire ; `true` : à l'appelant de lancer l'écriture du carnet (`save`).
fn change_in_memory(context: &CoreContext, owner: &str, change: impl FnOnce(&[Value]) -> Vec<Value>) -> bool {
    context.with_state(|outbox: &mut Outbox| {
        let next = change(&queue_in(outbox, owner));
        let book = outbox.book.get_or_insert_default();
        if next.is_empty() {
            book.remove(owner);
        } else {
            book.insert(owner.to_owned(), Value::Array(next));
        }
        outbox.dirty = true;
        !std::mem::replace(&mut outbox.saving, true)
    })
}

fn change(context: &CoreContext, owner: &str, change: impl FnOnce(&[Value]) -> Vec<Value>) {
    if change_in_memory(context, owner, change) {
        let task = context.clone();
        context.tasks.spawn(async move { save(&task).await });
    }
}

/// Le carnet sur le disque : une écriture à la fois, la dernière version gagne.
async fn save(context: &CoreContext) {
    loop {
        let book = context.with_state(|outbox: &mut Outbox| {
            if !std::mem::take(&mut outbox.dirty) {
                outbox.saving = false;
                return None;
            }
            Some(outbox.book.clone().unwrap_or_default())
        });
        let Some(book) = book else { return };
        let store = &context.services.store;
        // Un stockage plein ou refusé : le geste reste à l'écran, et son envoi est tenté.
        let _ = if book.is_empty() {
            store.remove(KEY).await
        } else {
            store.set(KEY, &Value::Object(book).to_string()).await
        };
    }
}

/// Un refus du serveur (l'écriture ne passera jamais) ; tout le reste est un échec de transport, gardé.
fn refused(code: &str) -> bool {
    matches!(code, "server_forbidden" | "server_not_found") || code.starts_with("octave_")
}

fn typed<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, Refusal> {
    // Une écriture que ce moteur ne sait pas lire ne partira jamais : un refus, elle quitte la file.
    serde_json::from_value(value.clone()).map_err(|_| Refusal("octave_unreadable_order"))
}

/// Ce que le serveur a répondu : illisible, c'est une panne du moment, l'écriture attend.
fn answered<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, Refusal> {
    serde_json::from_value(value).map_err(|_| Refusal("server_unreadable"))
}

/// L'écriture telle quelle (`sendRaw`).
async fn send_raw(context: &CoreContext, write: &Value) -> Result<(), Refusal> {
    let call = match write["kind"].as_str() {
        Some("listPrefs") => MusicCall::SaveListPrefs {
            key: typed(&write["key"])?,
            prefs: write["prefs"].clone(),
        },
        Some("playlistOrder") => MusicCall::ReorderPlaylist {
            id: typed(&write["playlistId"])?,
            entry_ids: typed(&write["entryIds"])?,
        },
        _ => MusicCall::ShelfOrder {
            section: typed(&write["section"])?,
            keys: typed(&write["keys"])?,
        },
    };
    net::run(context, call).await.map(|_| ())
}

/// Relire le serveur, fusionner, écrire (`sendMerged`).
async fn send_merged(context: &CoreContext, write: &Value) -> Result<(), Refusal> {
    let call = match write["kind"].as_str() {
        Some("listPrefs") => {
            // `base` absente : seul le tri avait changé.
            let write: ListPrefsWrite = typed(write)?;
            let ask = MusicCall::ListPrefs { key: write.key.clone() };
            let remote: MusicListPrefs = answered(net::run(context, ask).await?)?;
            MusicCall::SaveListPrefs {
                prefs: serde_json::to_value(replay_list_prefs(&write, &remote)).unwrap_or_default(),
                key: write.key,
            }
        }
        Some("playlistOrder") => {
            let write: PlaylistOrderWrite = typed(write)?;
            let ask = MusicCall::Playlist {
                id: write.playlist_id.clone(),
            };
            let fresh = fresh_entries(&net::run(context, ask).await?);
            let Some(entry_ids) = replay_playlist_order(&write, &fresh) else {
                return Ok(());
            };
            MusicCall::ReorderPlaylist {
                id: write.playlist_id,
                entry_ids,
            }
        }
        _ => {
            let section: String = typed(&write["section"])?;
            let shelves = net::run(context, MusicCall::Shelves).await?;
            let remote: Vec<String> = answered(shelves["order"][&section].clone()).unwrap_or_default();
            // Un geste d'avant le moteur n'a pas dit sa base : rien n'a bougé pour lui que ce qu'il range.
            let keys: Vec<String> = typed(&write["keys"])?;
            let base: Vec<String> = typed(&write["base"]).unwrap_or_else(|_| remote.clone());
            MusicCall::ShelfOrder {
                keys: replay_shelf_order(&base, &keys, &remote),
                section,
            }
        }
    };
    net::run(context, call).await.map(|_| ())
}

/// Les entrées de la playlist maintenant, sans les attentes de l'extension (elles n'ont pas d'entrée à ranger).
fn fresh_entries(detail: &Value) -> Vec<FreshEntry> {
    let entries = detail["entries"].as_array().into_iter().flatten();
    entries
        .filter_map(|entry| {
            let entry_id = entry["entryId"].as_str()?.to_owned();
            let key = entry["track"]["key"].as_str()?.to_owned();
            (!entry_id.starts_with("pending:")).then_some(FreshEntry { entry_id, key })
        })
        .collect()
}

/// Le dernier état de cette cible, envoyé (fusionné s'il a attendu) ; réussi ou refusé : retiré ; sinon gardé.
async fn drain(context: &CoreContext, owner: &str, target: &str, merge: bool) {
    if self::owner(context).as_deref() != Some(owner) {
        return;
    }
    let queued = context.read_state(|outbox: &Outbox| {
        queue_in(outbox, owner)
            .into_iter()
            .find(|queued| queued["target"] == target)
    });
    let Some(queued) = queued else { return };
    let write = &queued["write"];
    let sent = if merge || queued["deferred"] == true {
        send_merged(context, write).await
    } else {
        send_raw(context, write).await
    };
    match sent {
        Err(Refusal(code)) if !refused(code) => {
            change(context, owner, |queue| defer_order_write(queue, target));
            return;
        }
        _ => change(context, owner, |queue| {
            settle_order_write(queue, target, &queued["seq"])
        }),
    }
    if sent.is_ok() {
        // La copie gardée hors ligne suit le nouvel ordre.
        if let Some(playlist) = write["playlistId"].as_str() {
            signal_playlist(context, playlist);
        }
        let target = target.to_owned();
        context.events.emit(&Event::Octave(OctaveEvent::OrderSent { target }));
    }
}

/// Une cible à la fois : en vol, l'envoi demandé attend la fin du précédent (fusionné si l'un des deux l'était).
fn lane(context: &CoreContext, owner: String, target: String, merge: bool) {
    let busy = context.with_state(|outbox: &mut Outbox| match outbox.lanes.get_mut(&target) {
        Some(waiting) => {
            *waiting = Some(waiting.unwrap_or(false) || merge);
            true
        }
        None => {
            outbox.lanes.insert(target.clone(), None);
            false
        }
    });
    if busy {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        let mut merge = merge;
        loop {
            drain(&task, &owner, &target, merge).await;
            let again = task.with_state(|outbox: &mut Outbox| {
                let next = outbox.lanes.get_mut(&target).and_then(Option::take);
                if next.is_none() {
                    outbox.lanes.remove(&target);
                }
                next
            });
            let Some(next) = again else { return };
            merge = next;
        }
    });
}

/// Un geste d'ordre (`{ kind: "listPrefs" | "playlistOrder" | "shelfOrder", … }`) : gardé, puis envoyé. Rend quand il est
/// dans la file : l'envoi suit, et `octave.orderSent` le dit parti.
pub async fn send(context: &CoreContext, write: &Value) -> Result<(), Refusal> {
    let owner = owner(context).ok_or(Refusal("no_session"))?;
    load(context).await;
    watch(context);
    let now = context.now_ms();
    let seq = context.with_state(|outbox: &mut Outbox| {
        outbox.last_seq = (outbox.last_seq + 1).max(now);
        outbox.last_seq
    });
    let write_book = change_in_memory(context, &owner, |queue| enqueue_order_write(queue, write, &json!(seq)));
    let (task, target) = (context.clone(), order_write_target(write));
    context.tasks.spawn(async move {
        // Sur l'appareil AVANT de partir : une app tuée pendant l'envoi le reprend à l'ouverture suivante.
        if write_book {
            save(&task).await;
        }
        lane(&task, owner, target, false);
    });
    Ok(())
}

/// Tout ce qui attend part, FUSIONNÉ : une écriture encore là a attendu (l'app a pu être fermée avant l'envoi). Dès cet
/// appel, chaque retour du réseau en refait autant.
pub async fn flush(context: &CoreContext) {
    load(context).await;
    watch(context);
    if offline_now(context) {
        return;
    }
    let Some(owner) = owner(context) else { return };
    let targets: Vec<String> = context.read_state(|outbox: &Outbox| {
        let queue = queue_in(outbox, &owner);
        queue
            .iter()
            .filter_map(|queued| queued["target"].as_str().map(str::to_owned))
            .collect()
    });
    for target in targets {
        lane(context, owner.clone(), target, true);
    }
}

/// Les écritures en attente de la séance : ce que l'écran montre par-dessus ce que dit le serveur.
pub async fn pending(context: &CoreContext) -> Vec<Value> {
    load(context).await;
    let owner = owner(context);
    owner.map_or_else(Vec::new, |owner| {
        context.read_state(|outbox: &Outbox| queue_in(outbox, &owner))
    })
}

fn watch(context: &CoreContext) {
    let online = !offline_now(context);
    let first = context.with_state(|outbox: &mut Outbox| {
        outbox.online.get_or_insert(online);
        !std::mem::replace(&mut outbox.watching, true)
    });
    if !first {
        return;
    }
    let listener = context.clone();
    context.events.subscribe_typed(move |event| {
        let Event::Connectivity(ConnectivityEvent::Changed { view }) = event else {
            return;
        };
        let online = view.state == OfflineConnectivityState::Online;
        let was = listener.with_state(|outbox: &mut Outbox| outbox.online.replace(online));
        if online && was == Some(false) {
            let task = listener.clone();
            listener.tasks.spawn(async move { flush(&task).await });
        }
    });
}
