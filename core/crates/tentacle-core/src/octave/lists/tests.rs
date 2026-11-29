use serde::Deserialize;
use serde_json::{Value, json};

use super::list_order::*;
use super::order_merge::*;
use super::order_outbox::*;
use crate::octave::door::tests::ask;
use crate::octave::keys::{normalize_mbid, parse_track_key};
use crate::octave::parity_kit::{fnv1a, seeded_random};
use crate::octave::rights::{MusicRights, read_music_rights};
use crate::parity;

fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|key| (*key).to_owned()).collect()
}

#[test]
fn without_a_concurrent_change_the_merge_is_the_local_order() {
    let base = keys(&["a", "b", "c", "d"]);
    let local = keys(&["d", "a", "c", "b"]);
    assert_eq!(merge_order(&base, &local, &base, OrderMembership::Remote), local);
}

#[test]
fn a_track_removed_elsewhere_does_not_come_back() {
    let merged = merge_order(
        &keys(&["a", "b", "c"]),
        &keys(&["c", "b", "a"]),
        &keys(&["a", "c"]),
        OrderMembership::Remote,
    );
    assert!(!merged.contains(&"b".to_owned()));
}

/// Une grande liste se décrit par sa graine — le pendant de `big` du test TypeScript.
fn big(count: usize, seed: u32) -> Vec<String> {
    let mut list: Vec<String> = (0..count).map(|i| format!("k{i}")).collect();
    if seed == 0 {
        return list;
    }
    let mut rand = seeded_random(seed);
    for _ in 0..40 {
        let from = (rand() * list.len() as f64).floor() as usize;
        let key = list.remove(from);
        let to = (rand() * (list.len() as f64 + 1.0)).floor() as usize;
        list.insert(to, key);
    }
    list
}

fn sized(list: &Value, count: usize) -> Vec<String> {
    match list {
        Value::Array(keys) => keys.iter().filter_map(|key| key.as_str().map(str::to_owned)).collect(),
        other => big(count, other.get("seed").and_then(Value::as_u64).unwrap_or(0) as u32),
    }
}

#[derive(Deserialize)]
struct MergeInput {
    base: Value,
    local: Value,
    remote: Value,
    membership: String,
}

#[test]
fn merging_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<MergeInput, Value>("octave/order-merge.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let count = case.input.base.get("count").and_then(Value::as_u64).unwrap_or(0) as usize;
        let (base, local, remote) = (
            sized(&case.input.base, count),
            sized(&case.input.local, count),
            sized(&case.input.remote, count),
        );
        let membership = if case.input.membership == "union" {
            OrderMembership::Union
        } else {
            OrderMembership::Remote
        };
        let merged = merge_order(&base, &local, &remote, membership);
        let mut moved: Vec<&str> = moved_keys(&base, &local).into_iter().collect();
        moved.sort_unstable();
        let occurrences = with_occurrences(&local);
        let back: Vec<&str> = occurrences.iter().map(|key| without_occurrence(key)).collect();
        let got = json!({
            "count": merged.len(),
            "digest": fnv1a(&merged.join("\n")),
            "merged": if merged.len() <= 40 { json!(merged) } else { Value::Null },
            "moved": fnv1a(&moved.join("\n")),
            "occurrences": fnv1a(&occurrences.join("\n")),
            "back": fnv1a(&back.join("\n")),
        });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

#[test]
fn the_send_queue_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Vec<Value>, Vec<Value>>("octave/order-queue.cases.json");
    assert!(cases.len() >= 6);
    for case in cases {
        let mut queue: Vec<Value> = Vec::new();
        for (op, expected) in case.input.iter().zip(&case.expected) {
            let text = |field: &str| op[field].as_str().unwrap_or_default();
            let mut target = Value::Null;
            queue = match text("op") {
                "enqueue" => {
                    target = json!(order_write_target(&op["write"]));
                    enqueue_order_write(&queue, &op["write"], &op["seq"])
                }
                "settle" => settle_order_write(&queue, text("target"), &op["seq"]),
                "defer" => defer_order_write(&queue, text("target")),
                _ => parse_order_queue(op.get("raw").unwrap_or(&Value::Null)),
            };
            let got = json!({
                "queue": queue,
                "target": target,
                "pendingLiked": pending_list_prefs(&queue, "liked"),
                "pendingAlbums": pending_shelf_order(&queue, "albums"),
            });
            assert_eq!(&got, expected, "{} — {op}", case.name);
        }
    }
}

#[test]
fn replaying_matches_the_typescript_rule_through_the_door() {
    let cases = parity::load::<Value, Value>("octave/order-replay.cases.json");
    assert!(cases.len() >= 12);
    for case in cases {
        let mut intent = case.input.clone();
        intent["domain"] = json!("octave");
        intent["type"] = json!("orderReplay");
        let reply = ask(intent);
        assert_eq!(reply["data"], case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct PrefsInput {
    key: Value,
    #[serde(default)]
    value: Value,
}

#[test]
fn list_prefs_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<PrefsInput, Value>("octave/list-prefs.cases.json");
    assert!(cases.len() >= 20);
    for case in cases {
        let key = parse_list_key(&case.input.key);
        let mut value = case.input.value;
        if value.pointer("/custom/tooMany").is_some() {
            value["custom"] = Value::Array(
                (0..=MUSIC_LIST_CUSTOM_MAX)
                    .map(|i| json!({ "k": format!("k{i}") }))
                    .collect(),
            );
        }
        let got = json!({
            "key": key,
            "defaults": key.as_deref().map(default_list_prefs),
            "parsed": parse_list_prefs(&value),
            "directions": MUSIC_LIST_SORT_KEYS.map(default_direction),
        });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct CustomInput {
    subjects: Vec<ListOrderSubject>,
    custom: Option<Vec<MusicCustomEntry>>,
    newcomers: MusicListNewcomers,
    pending: Vec<bool>,
}

#[test]
fn the_custom_order_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<CustomInput, Value>("octave/list-custom.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let got = json!({
            "order": apply_custom_order(&input.subjects, input.custom.as_deref(), input.newcomers),
            "entries": custom_entries_of(&input.subjects, &input.pending),
        });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

#[test]
fn rights_and_keys_match_the_typescript_rules_on_the_shared_cases() {
    let rights = parity::load::<Value, Value>("octave/rights.cases.json");
    assert!(rights.len() >= 15);
    for case in rights {
        let read = read_music_rights(&case.input);
        let got = json!({ "effective": read.clone().unwrap_or_else(MusicRights::before), "rights": read });
        assert_eq!(got, case.expected, "{}", case.name);
    }
    let keys = parity::load::<Value, Value>("octave/keys.cases.json");
    assert!(keys.len() >= 30);
    for case in keys {
        let got =
            json!({ "parsed": case.input.as_str().and_then(parse_track_key), "mbid": normalize_mbid(&case.input) });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

/// Le tri d'une liste : l'hôte de test rend les rangs que le comparateur du TypeScript donnait aux textes du cas.
#[test]
fn a_list_sorts_as_the_typescript_does_with_the_host_comparing_the_texts() {
    use std::collections::HashMap;

    use crate::host::testing::TestHost;

    #[derive(serde::Deserialize)]
    struct SortCase {
        collation: Vec<(String, u32)>,
        #[serde(flatten)]
        ask: Value,
    }
    let cases = parity::load::<SortCase, Vec<usize>>("octave/list-sort.cases.json");
    assert!(cases.len() >= 35, "trop peu de cas : {}", cases.len());
    for case in cases {
        let host = TestHost::new();
        let ranks: HashMap<String, u32> = case.input.collation.into_iter().collect();
        host.platform
            .collate_with(move |keys, _| keys.iter().map(|key| ranks[key]).collect());
        let mut intent = case.input.ask;
        intent["domain"] = json!("octave");
        intent["type"] = json!("listSort");
        let reply = host.ask(intent);
        assert_eq!(reply["data"]["order"], json!(case.expected), "{} — {reply}", case.name);
    }
}

#[test]
fn a_track_keeps_its_identity_for_the_custom_order_as_the_typescript_names_it() {
    use crate::octave::lists::list_sort::list_alias;

    #[derive(serde::Deserialize)]
    struct AliasCase {
        recording: Option<String>,
        title: String,
        artist: String,
    }
    for case in parity::load::<AliasCase, Option<String>>("octave/list-alias.cases.json") {
        let input = &case.input;
        assert_eq!(
            list_alias(input.recording.as_deref(), &input.title, &input.artist),
            case.expected,
            "{}",
            case.name
        );
    }
}
