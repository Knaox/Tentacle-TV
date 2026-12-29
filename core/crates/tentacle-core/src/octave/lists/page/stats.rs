//! CE QUE LE SERVEUR SAIT DE CHAQUE RANGÉE POUR LA TRIER — `octave/lists/listStats.ts` : par entrée de playlist, par titre
//! de la bibliothèque (likés), et pour une attente l'heure de sa demande.
//!
//! Dans une playlist, une attente posée AVANT une entrée datée (un import entier, à sa place) prend la date de l'entrée qui
//! la précède, comme le serveur datera son arrivée. En fin de liste, c'est un ajout : sa demande, jamais avant l'entrée qui
//! la précède. Une attente qui n'est pas née d'un import est un ajout de l'utilisateur, où qu'elle soit : sa demande. PUR.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::octave::lists::list_sort::MusicListStats;

fn read(stats: &Value) -> Option<MusicListStats> {
    stats
        .is_object()
        .then(|| serde_json::from_value(stats.clone()).ok())
        .flatten()
}

fn operation(row: &Value) -> Option<&str> {
    row["pending"]["operationId"].as_str()
}

/// La date d'entrée de chaque attente d'une playlist (`placedPendingDates`).
fn placed(
    natural: &[Value],
    entry_date: &dyn Fn(&Value) -> Option<f64>,
    requested: &HashMap<&str, f64>,
    added: &HashSet<&str>,
) -> HashMap<String, Option<f64>> {
    let last_dated = natural.iter().rposition(|row| entry_date(row).is_some());
    let mut out = HashMap::new();
    let mut previous: Option<f64> = None;
    for (index, row) in natural.iter().enumerate() {
        let Some(operation) = operation(row) else {
            previous = entry_date(row).or(previous);
            continue;
        };
        let asked = requested.get(operation).copied();
        let mine = added.contains(operation);
        let at = if last_dated.is_some_and(|last| index < last) && !mine {
            previous
                .or_else(|| natural[index + 1..].iter().find_map(entry_date))
                .or(asked)
        } else {
            match (previous, asked) {
                (None, asked) => asked,
                (previous, None) => previous,
                (Some(previous), Some(asked)) => Some(previous.max(asked)),
            }
        };
        out.insert(operation.to_owned(), at);
        // Un ajout de l'utilisateur ne date pas l'attente posée qui le suit : elle prend la date de SA place.
        if !mine {
            previous = at.or(previous);
        }
    }
    out
}

/// Les statistiques de chaque rangée, dans l'ordre naturel (`makeStatsOf`). `source` : la playlist (ses entrées portent les
/// leurs), ou « Titres likés » (`stats`, par titre).
pub fn stats_of(natural: &[Value], source: &Value, pending: &[Value], playlist: bool) -> Vec<Option<MusicListStats>> {
    let by_entry: HashMap<&str, MusicListStats> = source["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| Some((entry["entryId"].as_str()?, read(&entry["stats"])?)))
        .collect();
    let requested: HashMap<&str, f64> = pending
        .iter()
        .filter_map(|item| Some((item["operationId"].as_str()?, item["createdAt"].as_f64()?)))
        .collect();
    let added: HashSet<&str> = pending
        .iter()
        .filter(|item| item["imported"] != true && !item["sourceIndex"].is_number())
        .filter_map(|item| item["operationId"].as_str())
        .collect();
    let entry_date = |row: &Value| by_entry.get(row["entryId"].as_str()?)?.added_at;
    let dates = if playlist {
        placed(natural, &entry_date, &requested, &added)
    } else {
        HashMap::new()
    };
    natural
        .iter()
        .map(|row| {
            if let Some(stats) = row["entryId"].as_str().and_then(|entry| by_entry.get(entry)) {
                return Some(stats.clone());
            }
            if let Some(operation) = operation(row) {
                return Some(MusicListStats {
                    added_at: dates
                        .get(operation)
                        .copied()
                        .unwrap_or_else(|| requested.get(operation).copied()),
                    plays: Some(0.0),
                    last_played_at: None,
                });
            }
            read(&source["stats"][row["track"]["jellyfinId"].as_str()?])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn entry(id: &str, added: Option<i64>) -> Value {
        let stats = added.map(|at| json!({ "addedAt": at, "plays": 2, "lastPlayedAt": null }));
        json!({ "entryId": id, "track": { "key": id }, "stats": stats })
    }

    fn row(id: &str) -> Value {
        json!({ "rowKey": id, "track": { "key": id, "jellyfinId": id }, "pending": null, "entryId": id })
    }

    fn wait(id: &str) -> Value {
        json!({ "rowKey": format!("pending:{id}"), "track": { "key": id }, "pending": { "operationId": id }, "entryId": null })
    }

    fn added_at(natural: &[Value], entries: &[Value], pending: &[Value]) -> Vec<Option<f64>> {
        let source = json!({ "entries": entries });
        let stats = stats_of(natural, &source, pending, true);
        stats
            .into_iter()
            .map(|stats| stats.and_then(|stats| stats.added_at))
            .collect()
    }

    #[test]
    fn an_imported_wait_takes_the_date_of_its_place_and_an_addition_the_hour_it_was_asked() {
        let natural = [row("a"), wait("import"), wait("mine"), row("b"), wait("late")];
        let entries = [entry("a", Some(100)), entry("b", Some(200))];
        let pending = [
            json!({ "operationId": "import", "createdAt": 900, "imported": true }),
            json!({ "operationId": "mine", "createdAt": 950 }),
            json!({ "operationId": "late", "createdAt": 150, "sourceIndex": 7 }),
        ];
        assert_eq!(
            added_at(&natural, &entries, &pending),
            [Some(100.0), Some(100.0), Some(950.0), Some(200.0), Some(200.0)],
            "en fin de liste : sa demande, jamais avant l'entrée qui la précède"
        );
    }

    #[test]
    fn at_the_head_an_import_takes_the_next_date_and_an_undated_list_says_nothing() {
        let pending = [json!({ "operationId": "w", "createdAt": 50, "sourceIndex": 0 })];
        assert_eq!(
            added_at(&[wait("w"), row("a")], &[entry("a", Some(100))], &pending),
            [Some(100.0), Some(100.0)]
        );
        assert_eq!(
            added_at(&[row("a"), wait("w")], &[entry("a", None)], &pending),
            [None, Some(50.0)]
        );
    }

    #[test]
    fn the_likes_read_theirs_by_track() {
        let source = json!({ "items": [], "stats": { "a": { "addedAt": 5, "plays": 1, "lastPlayedAt": 9 } } });
        let pending = [json!({ "operationId": "w", "createdAt": 50 })];
        let stats = stats_of(
            &[
                wait("w"),
                json!({ "rowKey": "a", "track": { "jellyfinId": "a" }, "pending": null, "entryId": null }),
                json!({ "rowKey": "b", "track": { "jellyfinId": "b" }, "pending": null, "entryId": null }),
            ],
            &source,
            &pending,
            false,
        );
        assert_eq!(stats[0].as_ref().unwrap().added_at, Some(50.0));
        assert_eq!(stats[1].as_ref().unwrap().last_played_at, Some(9.0));
        assert!(stats[2].is_none());
    }
}
