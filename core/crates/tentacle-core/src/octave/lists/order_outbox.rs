//! La FILE D'ENVOI des ordres — `octave/lists/orderOutbox.ts` : ce qu'un
//! glisser ou un tri a changé et que le serveur n'a pas encore reçu. Elle vit
//! sur l'appareil (clé `tentacle_octave_order_outbox`, inchangée) et se rejoue
//! au retour du réseau, fusionnée avec ce que le serveur a entre-temps.
//!
//! - Une écriture par CIBLE : la dernière gagne, mais la `base` reste celle du
//!   PREMIER geste en attente.
//! - `deferred` : un envoi a déjà échoué faute de réseau ; l'écriture se rejoue
//!   alors par fusion, jamais telle quelle.
//!
//! La file est relue du disque telle qu'elle y est (des objets JSON) : ce qui
//! est mal formé est ignoré, jamais une erreur.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::list_order::{MusicCustomEntry, MusicListPrefs};
use super::order_merge::{OrderMembership, merge_order, same_order, with_occurrences};
use crate::octave::js;

fn kind_of(write: &Value) -> Option<&str> {
    js::text(write.get("kind")).filter(|kind| matches!(*kind, "listPrefs" | "playlistOrder" | "shelfOrder"))
}

/// Un champ dans un gabarit de texte : `undefined` s'il manque.
fn templated(write: &Value, field: &str) -> String {
    match write.get(field) {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) => "null".to_owned(),
        Some(other) => other.to_string(),
        None => "undefined".to_owned(),
    }
}

/// La cible d'une écriture : une seule en attente par cible.
pub fn order_write_target(write: &Value) -> String {
    match js::text(write.get("kind")) {
        Some("listPrefs") => format!("prefs:{}", templated(write, "key")),
        Some("playlistOrder") => format!("order:{}", templated(write, "playlistId")),
        _ => format!("shelf:{}", templated(write, "section")),
    }
}

fn with_base(next: &Value, base: Option<&Value>) -> Value {
    let mut fields: Map<String, Value> = next.as_object().cloned().unwrap_or_default();
    match base {
        Some(base) => fields.insert("base".to_owned(), base.clone()),
        None => fields.remove("base"),
    };
    Value::Object(fields)
}

fn keep_base(previous: &Value, next: &Value) -> Value {
    let (before, after) = (js::text(previous.get("kind")), js::text(next.get("kind")));
    if before != after {
        return next.clone();
    }
    match after {
        // `previous.base ?? next.base` : seul le tri avait changé, le glisser apporte sa base.
        Some("listPrefs") => with_base(next, js::present(previous.get("base")).or(next.get("base"))),
        Some("playlistOrder" | "shelfOrder") => with_base(next, previous.get("base")),
        _ => next.clone(),
    }
}

fn target_of(queued: &Value) -> Option<&str> {
    js::text(queued.get("target"))
}

/// La file après un nouveau geste : il remplace l'écriture en attente de sa
/// cible, en gardant sa base.
pub fn enqueue_order_write(queue: &[Value], write: &Value, seq: &Value) -> Vec<Value> {
    let target = order_write_target(write);
    let previous = queue.iter().find(|queued| target_of(queued) == Some(target.as_str()));
    let mut queued = Map::new();
    queued.insert("target".to_owned(), Value::from(target.clone()));
    queued.insert(
        "write".to_owned(),
        previous.map_or_else(
            || write.clone(),
            |p| keep_base(p.get("write").unwrap_or(&Value::Null), write),
        ),
    );
    if let Some(deferred) = previous.map_or(Some(&Value::Bool(false)), |p| p.get("deferred")) {
        queued.insert("deferred".to_owned(), deferred.clone());
    }
    queued.insert("seq".to_owned(), seq.clone());
    let mut out: Vec<Value> = queue
        .iter()
        .filter(|queued| target_of(queued) != Some(target.as_str()))
        .cloned()
        .collect();
    out.push(Value::Object(queued));
    out
}

/// La file après un envoi réussi : l'écriture part, sauf si un geste plus
/// récent l'a remplacée entre-temps.
pub fn settle_order_write(queue: &[Value], target: &str, seq: &Value) -> Vec<Value> {
    queue
        .iter()
        .filter(|queued| !(target_of(queued) == Some(target) && same_number(queued.get("seq"), seq)))
        .cloned()
        .collect()
}

/// `a === b` pour deux nombres (`1` et `1.0` sont le même).
fn same_number(a: Option<&Value>, b: &Value) -> bool {
    match (a.and_then(Value::as_f64), b.as_f64()) {
        (Some(a), Some(b)) => a == b,
        _ => a == Some(b),
    }
}

/// La file après un envoi échoué faute de réseau : l'écriture se rejouera par fusion.
pub fn defer_order_write(queue: &[Value], target: &str) -> Vec<Value> {
    queue
        .iter()
        .map(|queued| {
            if target_of(queued) != Some(target) {
                return queued.clone();
            }
            let mut fields = queued.as_object().cloned().unwrap_or_default();
            fields.insert("deferred".to_owned(), Value::Bool(true));
            Value::Object(fields)
        })
        .collect()
}

/// Une file relue du disque ; ce qui est mal formé est ignoré.
pub fn parse_order_queue(raw: &Value) -> Vec<Value> {
    let Some(entries) = raw.as_array() else {
        return Vec::new();
    };
    entries
        .iter()
        .filter(|queued| {
            queued.is_object()
                && target_of(queued).is_some()
                && queued.get("seq").is_some_and(Value::is_number)
                && queued.get("write").and_then(kind_of).is_some()
        })
        .cloned()
        .collect()
}

/// Le tri et l'ordre personnalisé d'une liste (`PUT /api/music/lists/:key/prefs`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListPrefsWrite {
    pub key: String,
    pub prefs: MusicListPrefs,
    /// Les clés MONTRÉES avant le premier glisser en attente ; `null` : seul le tri a changé.
    pub base: Option<Vec<String>>,
}

/// La préférence à écrire au rejeu, d'après celle du serveur maintenant. Le tri
/// et le sens choisis hors ligne gagnent ; l'ordre personnalisé se fusionne.
pub fn replay_list_prefs(write: &ListPrefsWrite, remote: &MusicListPrefs) -> MusicListPrefs {
    let local = &write.prefs;
    // Seul le tri a changé : l'ordre personnalisé est celui du serveur.
    let (Some(base), Some(local_custom)) = (&write.base, &local.custom) else {
        return MusicListPrefs {
            custom: remote.custom.clone().or_else(|| local.custom.clone()),
            ..local.clone()
        };
    };
    // Jamais réordonnée ailleurs : rien à fusionner.
    let Some(remote_custom) = &remote.custom else {
        return local.clone();
    };
    let keys = |entries: &[MusicCustomEntry]| entries.iter().map(|entry| entry.k.clone()).collect::<Vec<_>>();
    let merged = merge_order(base, &keys(local_custom), &keys(remote_custom), OrderMembership::Union);
    let mut entry_of: HashMap<&str, &MusicCustomEntry> = HashMap::new();
    for entry in remote_custom.iter().chain(local_custom) {
        entry_of.insert(&entry.k, entry);
    }
    let custom = merged
        .into_iter()
        .map(|k| {
            entry_of
                .get(k.as_str())
                .map_or(MusicCustomEntry { k, r: None }, |entry| (*entry).clone())
        })
        .collect();
    MusicListPrefs {
        custom: Some(custom),
        ..local.clone()
    }
}

/// L'ordre d'une playlist Jellyfin (`PUT /api/music/playlists/:id/order`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct PlaylistOrderWrite {
    pub playlist_id: String,
    /// Les entrées dans l'ordre voulu, telles que l'appareil les connaissait.
    pub entry_ids: Vec<String>,
    /// Les mêmes, par clé de titre (les entrées changent quand Jellyfin réécrit la playlist).
    pub keys: Vec<String>,
    /// Les clés des entrées dans l'ordre d'avant le premier glisser en attente.
    pub base: Vec<String>,
}

/// Une entrée de la playlist telle qu'elle est maintenant.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct FreshEntry {
    pub entry_id: String,
    pub key: String,
}

/// Les entrées à envoyer au rejeu, d'après la playlist maintenant ; `None` :
/// elle est déjà dans cet ordre.
pub fn replay_playlist_order(write: &PlaylistOrderWrite, fresh: &[FreshEntry]) -> Option<Vec<String>> {
    let fresh_keys: Vec<String> = fresh.iter().map(|entry| entry.key.clone()).collect();
    let remote = with_occurrences(&fresh_keys);
    let merged = merge_order(
        &with_occurrences(&write.base),
        &with_occurrences(&write.keys),
        &remote,
        OrderMembership::Remote,
    );
    if same_order(&merged, &remote) {
        return None;
    }
    let entry_of: HashMap<&str, &str> = remote
        .iter()
        .zip(fresh)
        .map(|(key, entry)| (key.as_str(), entry.entry_id.as_str()))
        .collect();
    Some(
        merged
            .iter()
            .filter_map(|key| entry_of.get(key.as_str()).map(|id| (*id).to_owned()))
            .collect(),
    )
}

/// L'ordre d'une rubrique à écrire au rejeu, d'après celui du serveur maintenant.
pub fn replay_shelf_order(base: &[String], keys: &[String], remote: &[String]) -> Vec<String> {
    merge_order(base, keys, remote, OrderMembership::Union)
}

fn pending_write<'a>(queue: &'a [Value], target: &str, kind: &str) -> Option<&'a Value> {
    let queued = queue.iter().find(|queued| target_of(queued) == Some(target))?;
    queued
        .get("write")
        .filter(|write| js::text(write.get("kind")) == Some(kind))
}

/// Ce que voit l'appareil tant que l'écriture n'est pas partie : la préférence
/// en attente la plus récente.
pub fn pending_list_prefs<'a>(queue: &'a [Value], key: &str) -> Option<&'a Value> {
    pending_write(queue, &format!("prefs:{key}"), "listPrefs").and_then(|write| write.get("prefs"))
}

/// L'ordre de rubrique en attente, s'il y en a un.
pub fn pending_shelf_order<'a>(queue: &'a [Value], section: &str) -> Option<&'a Value> {
    pending_write(queue, &format!("shelf:{section}"), "shelfOrder").and_then(|write| write.get("keys"))
}
