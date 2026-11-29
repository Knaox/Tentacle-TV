//! La mise en file et la liste, rejouées contre le TypeScript : chaque cas
//! est un scénario (des lots, un titre vu, du SQL brut) joué des deux côtés
//! sur une base en mémoire — ce que la page reçoit, et ce que la base garde.

use rusqlite::types::ValueRef;
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::Value;

use crate::offline::engine::enqueue::{
    EnqueueItem, OfflineEnqueueItemInput, enqueue_batch, media_rel_path, needed_bytes_for, normalize_enqueue_item,
};
use crate::offline::engine::listing::{list_for_user, state_for_item};
use crate::offline::engine::paths::CAPACITY_MARGIN_BYTES;
use crate::offline::engine::testing::database;
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Step {
    #[serde(rename_all = "camelCase")]
    Enqueue {
        user_id: String,
        items: Vec<OfflineEnqueueItemInput>,
        free_bytes: i64,
        now_ms: i64,
        margin: Option<i64>,
    },
    #[serde(rename_all = "camelCase")]
    Watch {
        user_id: String,
        item_id: String,
    },
    Sql {
        sql: String,
    },
}

#[derive(Deserialize)]
struct Input {
    steps: Vec<Step>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Expected {
    outcomes: Vec<String>,
    rel_paths: Vec<String>,
    needed_again: i64,
    lists: Vec<String>,
    states: Vec<String>,
    files: String,
    claims: String,
    meta: String,
}

/// Les lignes d'une table, colonne par colonne — ce que la base garde.
fn rows(db: &Connection, query: &str) -> String {
    let mut statement = db.prepare(query).expect("la requête");
    let columns = statement.column_count();
    let lines: Vec<Vec<Value>> = statement
        .query_map([], |row| {
            (0..columns)
                .map(|index| {
                    Ok(match row.get_ref(index)? {
                        ValueRef::Null => Value::Null,
                        ValueRef::Integer(number) => Value::from(number),
                        ValueRef::Real(number) => Value::from(number),
                        ValueRef::Text(text) => Value::from(String::from_utf8_lossy(text).into_owned()),
                        ValueRef::Blob(_) => Value::from("blob"),
                    })
                })
                .collect()
        })
        .expect("la lecture")
        .collect::<Result<_, _>>()
        .expect("les lignes");
    serde_json::to_string(&lines).expect("les lignes s'écrivent")
}

/// `JSON.stringify` d'une réponse — les noms et l'ordre que la page lit.
fn written<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("la réponse s'écrit")
}

fn replay(steps: Vec<Step>) -> Expected {
    let db = database();
    let mut users: Vec<String> = Vec::new();
    let mut outcomes = Vec::new();
    let mut last: Vec<EnqueueItem> = Vec::new();
    for step in steps {
        match step {
            Step::Sql { sql } => db.execute_batch(&sql).expect("le SQL du scénario"),
            Step::Watch { user_id, item_id } => {
                db.execute(
                    "INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at) VALUES (?, ?, 0, 1, 1)",
                    params![user_id, item_id],
                )
                .expect("la progression");
            }
            Step::Enqueue {
                user_id,
                items,
                free_bytes,
                now_ms,
                margin,
            } => {
                if !users.contains(&user_id) {
                    users.push(user_id.clone());
                }
                last = items.into_iter().map(normalize_enqueue_item).collect();
                let margin = margin.unwrap_or(CAPACITY_MARGIN_BYTES);
                outcomes.push(match enqueue_batch(&db, &user_id, &last, free_bytes, now_ms, margin) {
                    Ok(outcome) => written(&outcome),
                    Err(error) => format!("refus:{}", error.code()),
                });
            }
        }
    }
    Expected {
        outcomes,
        rel_paths: last.iter().map(media_rel_path).collect(),
        needed_again: needed_bytes_for(&db, &last).expect("le besoin"),
        lists: users
            .iter()
            .map(|user| written(&list_for_user(&db, user).expect("la liste")))
            .collect(),
        states: users
            .iter()
            .map(|user| {
                let states: Vec<_> = last
                    .iter()
                    .map(|item| state_for_item(&db, user, &item.item_id).expect("l'état"))
                    .collect();
                written(&states)
            })
            .collect(),
        files: rows(
            &db,
            "SELECT id, item_id, media_source_id, variant, preset, rel_path, expected_size, bytes_done, status, error_code, created_at, updated_at, paused_by_user, audio_stream_index, burn_subtitle_index, subtitles_json, retry_count, next_retry_at, phase FROM files ORDER BY id",
        ),
        claims: rows(
            &db,
            "SELECT jellyfin_user_id, file_id, auto_delete_after_watch, created_at, auto_delete_delay_minutes, delete_scheduled_at FROM claims ORDER BY id",
        ),
        meta: rows(
            &db,
            "SELECT item_id, kind, series_id, season_id, library_id, runtime_ticks, title, series_name, index_number, parent_index_number, meta_version, created_at, updated_at FROM item_meta ORDER BY item_id",
        ),
    }
}

#[test]
fn enqueueing_and_listing_leave_what_typescript_leaves() {
    let cases = parity::load::<Input, Expected>("offline/engine.enqueueBatch.cases.json");
    assert!(cases.len() >= 70, "le jeu de cas communs est trop mince");
    for case in cases {
        let actual = replay(case.input.steps);
        let expected = case.expected;
        // Champ par champ : un écart nomme ce qui diffère, pas un bloc de 3 000 caractères.
        assert_eq!(actual.outcomes, expected.outcomes, "réponses — {}", case.name);
        assert_eq!(actual.rel_paths, expected.rel_paths, "chemins — {}", case.name);
        assert_eq!(actual.needed_again, expected.needed_again, "besoin — {}", case.name);
        assert_eq!(actual.lists, expected.lists, "listes — {}", case.name);
        assert_eq!(actual.states, expected.states, "états — {}", case.name);
        assert_eq!(actual.files, expected.files, "files — {}", case.name);
        assert_eq!(actual.claims, expected.claims, "claims — {}", case.name);
        assert_eq!(actual.meta, expected.meta, "item_meta — {}", case.name);
    }
}
