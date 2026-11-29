//! Les titres EN ATTENTE d'une playlist — `shared/octave/pendingMerge.ts` › `mergePlaylist` et
//! `music/musicSourceOrder.ts` › `sourcePlacer` : chaque ajout que l'extension de musique tient encore paraît à sa
//! place (la position voulue, la fin si elle n'en dit pas) ; une attente d'un IMPORT qui dit son rang dans la source
//! (`sourceIndex`), dans une playlist dont les entrées disent le leur : juste après le titre qui la précède dans la
//! source. Un titre déjà là (même enregistrement, même clé) ne s'y montre pas deux fois — sauf un doublon CONFIRMÉ.

use std::cmp::Ordering;
use std::collections::HashSet;

use serde_json::{Value, json};

use super::pending_liked::pending_row;

/// `Number.MAX_SAFE_INTEGER` : la position d'une attente qui n'en dit pas (la fin).
const END: f64 = 9_007_199_254_740_991.0;

fn number(value: &Value) -> Option<f64> {
    value.as_f64()
}

/// `sourcePlacer` : pour un rang de la source, la place juste après la dernière entrée de rang inférieur ou égal,
/// sinon celle de la première entrée de rang supérieur ; `None` : aucune entrée ne dit son rang.
pub fn source_placer(ranks: &[Option<f64>]) -> impl Fn(f64) -> Option<f64> {
    // Par rang distinct : la PREMIÈRE et la DERNIÈRE entrée qui le portent.
    let mut seen: Vec<(f64, usize, usize)> = Vec::new();
    for (index, rank) in ranks.iter().enumerate() {
        let Some(rank) = *rank else { continue };
        match seen.iter_mut().find(|(known, _, _)| *known == rank) {
            Some(entry) => entry.2 = index,
            None => seen.push((rank, index, index)),
        }
    }
    seen.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal));
    move |rank| {
        let below = seen.partition_point(|(known, _, _)| *known <= rank);
        if below > 0 {
            return Some((seen[below - 1].2 + 1) as f64);
        }
        seen.get(below).map(|(_, first, _)| *first as f64)
    }
}

fn recording(track: &Value) -> Option<&str> {
    track
        .pointer("/mbids/recording")
        .and_then(Value::as_str)
        .filter(|mbid| !mbid.is_empty())
}

/// `mergePlaylist` : les entrées de Jellyfin dans leur ordre, chaque attente de CETTE playlist glissée à sa place.
pub fn merge_playlist(entries: &[Value], pending: &[Value], playlist_id: &str) -> Vec<Value> {
    let mut ordered: Vec<&Value> = entries.iter().collect();
    let position = |entry: &Value| entry["position"].as_f64().unwrap_or(0.0);
    ordered.sort_by(|a, b| position(a).partial_cmp(&position(b)).unwrap_or(Ordering::Equal));
    let recordings: HashSet<&str> = ordered.iter().filter_map(|entry| recording(&entry["track"])).collect();
    let keys: HashSet<&str> = ordered
        .iter()
        .filter_map(|entry| entry["track"]["key"].as_str())
        .collect();
    let ranks: Vec<Option<f64>> = ordered.iter().map(|entry| number(&entry["sourceIndex"])).collect();
    let place = source_placer(&ranks);
    let mut waiting: Vec<(&Value, f64)> = pending
        .iter()
        .filter(|item| item["kind"] == "playlistAdd" && item["playlistId"].as_str() == Some(playlist_id))
        .filter(|item| {
            let track = &item["track"];
            let there = recording(track).is_some_and(|mbid| recordings.contains(mbid))
                || track["key"].as_str().is_some_and(|key| keys.contains(key));
            item["duplicate"] == true || !there
        })
        .map(|item| {
            let wanted = number(&item["position"]).unwrap_or(END);
            (item, number(&item["sourceIndex"]).and_then(&place).unwrap_or(wanted))
        })
        .collect();
    let rank = |item: &Value| number(&item["sourceIndex"]).unwrap_or(0.0);
    let created = |item: &Value| item["createdAt"].as_f64().unwrap_or(0.0);
    waiting.sort_by(|(a, at), (b, bt)| {
        let by = |x: f64, y: f64| x.partial_cmp(&y).unwrap_or(Ordering::Equal);
        by(*at, *bt).then(by(rank(a), rank(b))).then(by(created(a), created(b)))
    });
    let mut rows = Vec::with_capacity(ordered.len() + waiting.len());
    let mut next = waiting.iter().peekable();
    for (index, entry) in ordered.iter().enumerate() {
        while let Some((item, _)) = next.next_if(|(_, at)| *at <= index as f64) {
            rows.push(pending_row(item));
        }
        let id = entry["entryId"].as_str().unwrap_or_default();
        rows.push(json!({ "rowKey": id, "track": entry["track"], "pending": null, "entryId": entry["entryId"] }));
    }
    rows.extend(next.map(|(item, _)| pending_row(item)));
    rows
}
