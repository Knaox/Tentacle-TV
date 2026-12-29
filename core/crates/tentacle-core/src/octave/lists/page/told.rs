//! UNE RANGÉE de la liste, telle que la page la reçoit, et telle que le glisser la lit. PUR.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::{ListPageRow, RowSuggestion, RowWait};
use crate::octave::lists::list_move::ListMoveRow;
use crate::octave::lists::list_order::{MusicListPrefs, default_direction};

/// « Jellyfin fait foi » : une attente que la bibliothèque a se montre comme son titre ; déjà une rangée réelle, elle s'efface.
pub(super) fn library_first(rows: Vec<Value>, owned: &HashMap<String, Value>) -> Vec<Value> {
    if owned.is_empty() {
        return rows;
    }
    let mut real: HashSet<String> = rows
        .iter()
        .filter(|row| row["pending"].is_null())
        .filter_map(|row| row["track"]["key"].as_str().map(str::to_owned))
        .collect();
    rows.into_iter()
        .filter_map(|mut row| {
            let waiting = !row["pending"].is_null() && row["track"]["jellyfinId"].is_null();
            let own = waiting
                .then(|| owned.get(row["track"]["key"].as_str()?))
                .flatten()
                .cloned();
            let Some(own) = own else { return Some(row) };
            if !real.insert(own["key"].as_str().unwrap_or_default().to_owned()) {
                return None;
            }
            row["track"] = own;
            row["pending"]["failed"] = json!(false);
            row["pending"]["note"] = Value::Null;
            Some(row)
        })
        .collect()
}

/// Les deux sens du tri choisi, celui d'office d'abord ; un ordre à soi n'en a pas.
pub(super) fn directions(prefs: Option<&MusicListPrefs>) -> Vec<String> {
    let Some(prefs) = prefs.filter(|prefs| prefs.sort != "custom") else {
        return Vec::new();
    };
    let first = default_direction(&prefs.sort);
    let second = if first == "asc" { "desc" } else { "asc" };
    vec![first.to_owned(), second.to_owned()]
}

pub(super) fn row_of(row: &Value) -> ListPageRow {
    ListPageRow {
        row_key: row["rowKey"].as_str().unwrap_or_default().to_owned(),
        track: row["track"].clone(),
        pending: row["pending"]["operationId"].as_str().map(|operation| RowWait {
            operation_id: operation.to_owned(),
            failed: row["pending"]["failed"] == true,
            note: row["pending"]["note"].as_str().map(str::to_owned),
        }),
        entry_id: row["entryId"].as_str().map(str::to_owned),
        suggestion: None,
    }
}

/// Une suggestion n'est pas une entrée de la playlist : ni retrait, ni glisser ; elle dit d'où elle vient.
pub(super) fn suggestion_of(one: &Value) -> ListPageRow {
    let id = one["id"].as_str().unwrap_or_default().to_owned();
    ListPageRow {
        row_key: format!("suggestion:{id}"),
        track: one["track"].clone(),
        pending: None,
        entry_id: None,
        suggestion: Some(RowSuggestion {
            id,
            after: one["after"].as_str().map(str::to_owned),
            plays: one["plays"].as_i64().unwrap_or_default() as i32,
            keep_offline: one["keepOffline"] == true,
        }),
    }
}

pub(super) fn move_row(row: &Value) -> ListMoveRow {
    let track = &row["track"];
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    ListMoveRow {
        row_key: text(&row["rowKey"]),
        key: text(&track["key"]),
        title: text(&track["title"]),
        artist: text(&track["artists"][0]["name"]),
        recording: track["mbids"]["recording"].as_str().map(str::to_owned),
        pending: !row["pending"].is_null(),
        entry_id: row["entryId"].as_str().map(str::to_owned),
    }
}
