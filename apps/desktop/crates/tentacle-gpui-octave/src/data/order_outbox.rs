//! La FILE D'ENVOI des ordres, sur l'appareil — `orderOutbox.ts` d'api-client (lot « ol ») : un tri ou un glisser
//! s'applique tout de suite, entre ici (`tentacle_octave_order_outbox` : la file survit à la fermeture de l'app),
//! puis part. Faute de réseau, il attend et se REJOUE au retour (`useOrderOutboxReplay` : au démarrage en ligne et à
//! chaque retour du réseau), FUSIONNÉ avec ce que le serveur a entre-temps. Les règles sont au moteur (`orderQueue` :
//! enqueue, settle, defer ; `orderReplay` : la fusion) ; ici, le stockage, les appels et l'ordre des envois.
//!
//! Par identité (serveur et compte) — jamais rejouée au nom d'un autre. Un REFUS du serveur (droit retiré, playlist
//! supprimée, Octave absent) retire l'écriture ; un échec de transport la garde. Le moteur ne dit pas un 400 d'un 500
//! (`server_error`) : gardé, comme un 500 — le geste suivant sur la même cible le remplace. Une cible n'a qu'un envoi
//! en vol à la fois (`lane`) : un geste qui arrive pendant ce temps part après lui.

use std::collections::HashMap;

use gpui::{App, AsyncApp, Context, Global, Subscription};
use serde_json::{Map, Value, json};
use tentacle_client::{Client, MusicCall, OfflineConnectivityState};
use tentacle_gpui_kit::{connectivity, device, engine, session};

use super::{door, music};

/// La clé de stockage (traversée par une chaîne : ne se renomme jamais).
const KEY: &str = "tentacle_octave_order_outbox";

#[derive(Default)]
struct Outbox {
    /// Le dernier numéro donné (`lastSeq` : jamais deux fois le même, même dans la même milliseconde).
    last_seq: u64,
    /// Les cibles en vol ; `Some(merge)` : un autre envoi attend la fin de celui-ci.
    lanes: HashMap<String, Option<bool>>,
    /// En ligne au dernier regard (le rejeu part au passage à `true`).
    online: bool,
}

impl Global for Outbox {}

fn owner(cx: &App) -> Option<String> {
    let view = session::view(cx)?;
    Some(format!("{}|{}", view.server_url, view.user_id))
}

fn book(cx: &App) -> Map<String, Value> {
    device::get(KEY, cx)
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default()
}

fn queue_of(owner: &str, cx: &App) -> Value {
    book(cx).get(owner).cloned().unwrap_or_else(|| json!([]))
}

fn store(owner: &str, queue: Value, cx: &App) {
    let mut book = book(cx);
    if queue.as_array().is_some_and(|queue| !queue.is_empty()) {
        book.insert(owner.to_owned(), queue);
    } else {
        book.remove(owner);
    }
    if book.is_empty() {
        device::remove(KEY, cx);
    } else {
        device::set(KEY, &Value::Object(book).to_string(), cx);
    }
}

/// Un refus du serveur (l'écriture ne passera jamais) ; tout le reste est un échec de transport, gardé.
fn refused(code: &str) -> bool {
    matches!(code, "server_forbidden" | "server_not_found") || code.starts_with("octave_")
}

/// Une opération de file au moteur ; la file rendue (et la cible d'une écriture posée).
async fn queue_op(client: &Client, queue: Value, op: Value) -> Option<(Value, Option<String>)> {
    let mut intent = op;
    intent["type"] = json!("orderQueue");
    intent["queue"] = queue;
    let told = door::ask(client, intent).await.ok()?;
    Some((told["queue"].clone(), told["target"].as_str().map(str::to_owned)))
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().map(str::to_owned))
        .collect()
}

/// L'écriture telle quelle (`sendRaw`).
async fn send_raw(client: &Client, write: &Value) -> Result<(), String> {
    let call = match write["kind"].as_str() {
        Some("listPrefs") => MusicCall::SaveListPrefs {
            key: write["key"].as_str().unwrap_or_default().to_owned(),
            prefs: write["prefs"].clone(),
        },
        Some("playlistOrder") => MusicCall::ReorderPlaylist {
            id: write["playlistId"].as_str().unwrap_or_default().to_owned(),
            entry_ids: strings(&write["entryIds"]),
        },
        _ => MusicCall::ShelfOrder {
            section: write["section"].as_str().unwrap_or_default().to_owned(),
            keys: strings(&write["keys"]),
        },
    };
    music::music(client, call).await.map(|_| ())
}

async fn replay(client: &Client, ask: Value) -> Result<Value, String> {
    let mut intent = ask;
    intent["type"] = json!("orderReplay");
    door::ask(client, intent).await
}

/// Relire le serveur, fusionner, écrire (`sendMerged`).
async fn send_merged(client: &Client, write: &Value) -> Result<(), String> {
    match write["kind"].as_str() {
        Some("listPrefs") => {
            let key = write["key"].as_str().unwrap_or_default().to_owned();
            let remote = music::music(client, MusicCall::ListPrefs { key: key.clone() }).await?;
            let told = replay(client, json!({ "kind": "listPrefs", "write": write, "remote": remote })).await?;
            let call = MusicCall::SaveListPrefs {
                key,
                prefs: told["prefs"].clone(),
            };
            music::music(client, call).await.map(|_| ())
        }
        Some("playlistOrder") => {
            let id = write["playlistId"].as_str().unwrap_or_default().to_owned();
            let detail = music::music(client, MusicCall::Playlist { id: id.clone() }).await?;
            let fresh: Vec<Value> = detail["entries"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|entry| !entry["entryId"].as_str().unwrap_or_default().starts_with("pending:"))
                .map(|entry| json!({ "entryId": entry["entryId"], "key": entry["track"]["key"] }))
                .collect();
            let told = replay(
                client,
                json!({ "kind": "playlistOrder", "write": write, "fresh": fresh }),
            )
            .await?;
            if told["entryIds"].is_array() {
                let call = MusicCall::ReorderPlaylist {
                    id,
                    entry_ids: strings(&told["entryIds"]),
                };
                music::music(client, call).await.map(|_| ())
            } else {
                Ok(())
            }
        }
        _ => send_raw(client, write).await,
    }
}

/// Après un envoi réussi : la vérité du serveur (fusionnée) revient à l'écran (`refetchAfterOrderWrite`).
fn refresh(write: &Value, cx: &mut App) {
    match write["kind"].as_str() {
        Some("listPrefs") => super::list_view::reload(write["key"].as_str().unwrap_or_default(), cx),
        Some("playlistOrder") => {
            let id = write["playlistId"].as_str().unwrap_or_default();
            engine::invalidate(cx, &engine::QueryKey::new("octave.playlist", &id.to_owned()));
            super::playlist_add::notify_changed(cx);
            super::offline_sync::playlist_changed(id, cx);
        }
        _ => {}
    }
}

/// Le dernier état de cette cible, envoyé (fusionné s'il a attendu) ; réussi ou refusé : retiré ; sinon gardé.
async fn drain(client: &Client, owner: &str, target: &str, merge: bool, cx: &mut AsyncApp) {
    let (current, queue) = cx.update(|cx| (self::owner(cx), queue_of(owner, cx)));
    if current.as_deref() != Some(owner) {
        return;
    }
    let Some(queued) = queue
        .as_array()
        .and_then(|queue| queue.iter().find(|item| item["target"] == target).cloned())
    else {
        return;
    };
    let write = &queued["write"];
    let sent = if merge || queued["deferred"] == true {
        send_merged(client, write).await
    } else {
        send_raw(client, write).await
    };
    let op = match &sent {
        Err(code) if !refused(code) => json!({ "op": "defer", "target": target }),
        _ => json!({ "op": "settle", "target": target, "seq": queued["seq"] }),
    };
    let queue = cx.update(|cx| queue_of(owner, cx));
    if let Some((next, _)) = queue_op(client, queue, op).await {
        cx.update(|cx| store(owner, next, cx));
    }
    if sent.is_ok() {
        cx.update(|cx| refresh(write, cx));
    }
}

/// Une cible à la fois : en vol, l'envoi demandé attend la fin du précédent (fusionné si l'un des deux l'était).
fn lane(owner: String, target: String, merge: bool, cx: &mut App) {
    let outbox = cx.default_global::<Outbox>();
    if let Some(waiting) = outbox.lanes.get_mut(&target) {
        *waiting = Some(waiting.unwrap_or(false) || merge);
        return;
    }
    outbox.lanes.insert(target.clone(), None);
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let mut merge = merge;
        loop {
            drain(&client, &owner, &target, merge, cx).await;
            let again = cx.update(|cx| {
                let lanes = &mut cx.default_global::<Outbox>().lanes;
                match lanes.get_mut(&target).and_then(Option::take) {
                    Some(next) => Some(next),
                    None => {
                        lanes.remove(&target);
                        None
                    }
                }
            });
            match again {
                Some(next) => merge = next,
                None => break,
            }
        }
    })
    .detach();
}

/// Un geste d'ordre (`{ kind: "listPrefs" | "playlistOrder" | "shelfOrder", … }`) : gardé, puis envoyé — le
/// dernier d'une cible gagne. Sans identité : l'envoi direct d'avant.
pub fn send(write: Value, cx: &mut App) {
    let client = engine::client(cx);
    let Some(owner) = owner(cx) else {
        cx.spawn(async move |cx| {
            if send_raw(&client, &write).await.is_ok() {
                cx.update(|cx| refresh(&write, cx));
            }
        })
        .detach();
        return;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64);
    let outbox = cx.default_global::<Outbox>();
    outbox.last_seq = (outbox.last_seq + 1).max(now);
    let seq = outbox.last_seq;
    cx.spawn(async move |cx| {
        let queue = cx.update(|cx| queue_of(&owner, cx));
        let op = json!({ "op": "enqueue", "write": write, "seq": seq });
        let Some((next, Some(target))) = queue_op(&client, queue, op).await else {
            return;
        };
        cx.update(|cx| {
            store(&owner, next, cx);
            lane(owner, target, false, cx);
        });
    })
    .detach();
}

/// Tout ce qui attend part, FUSIONNÉ (une écriture encore là a attendu : l'app a pu être fermée avant l'envoi).
pub fn flush(cx: &mut App) {
    let Some(owner) = owner(cx) else { return };
    let targets: Vec<String> = queue_of(&owner, cx)
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["target"].as_str().map(str::to_owned))
        .collect();
    for target in targets {
        lane(owner.clone(), target, true, cx);
    }
}

fn online(cx: &App) -> bool {
    connectivity::view(cx).is_some_and(|view| view.state == OfflineConnectivityState::Online)
}

/// Au passage en ligne (le démarrage en ligne, chaque retour du réseau) : le rejeu.
fn wake(cx: &mut App) {
    let now = online(cx);
    let outbox = cx.default_global::<Outbox>();
    let was = std::mem::replace(&mut outbox.online, now);
    if now && !was {
        flush(cx);
    }
}

/// Le rejeu, tenu par la page d'Octave (`useOrderOutboxReplay`, monté une fois dans Octave).
pub fn observe<V: 'static>(cx: &mut Context<V>) -> Subscription {
    wake(cx);
    connectivity::observe(cx, |_, cx| wake(cx))
}
