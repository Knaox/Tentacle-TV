//! Octave par la PORTE : les mêmes règles, en JSON, de bout en bout.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

/// Une intention par la porte, sur un cœur de test neuf.
pub(crate) fn ask(intent: Value) -> Value {
    TestHost::new().ask(intent)
}

/// De même, le stockage de l'appareil garni d'abord (`clé`, `valeur`) ; rend
/// aussi l'hôte, pour relire ce que le cœur y a écrit.
pub(crate) fn ask_with(items: &[(&str, String)], intent: Value) -> (Value, TestHost) {
    let host = TestHost::new();
    for (key, value) in items {
        host.platform.set_item(key, value);
    }
    let reply = host.ask(intent);
    (reply, host)
}

fn track(id: &str) -> Value {
    json!({ "key": format!("jf:{id}"), "jellyfinId": id, "title": id, "artists": [], "durationMs": 60_000 })
}

#[test]
fn a_queue_is_born_played_and_resumed_through_the_door() {
    let created = ask(
        json!({ "domain": "octave", "type": "queueCreate", "tracks": [track("a"), track("b"), track("c")], "startIndex": 1, "options": { "contextId": "album:x" } }),
    );
    assert_eq!(created["status"], "ok");
    assert_eq!(created["domain"], "octave");
    assert_eq!(created["type"], "queueCreate");
    let queue = created["data"]["queue"].clone();
    assert_eq!(queue["cursor"], 1);
    assert_eq!(created["data"]["uids"]["uidSeq"], 3);

    let env = json!({ "uidSeq": 3 });
    let next = ask(
        json!({ "domain": "octave", "type": "queueApply", "queue": queue, "gesture": { "type": "playNext", "tracks": [track("x")] }, "env": env }),
    );
    assert_eq!(next["data"]["outcome"], "changed");
    assert_eq!(next["data"]["uids"]["uidSeq"], 4);
    let queue = next["data"]["queue"].clone();

    let view = ask(json!({ "domain": "octave", "type": "queueView", "queue": queue, "env": { "uidSeq": 4 } }));
    assert_eq!(view["data"]["currentUid"], "q2");
    assert_eq!(view["data"]["nextManualUid"], "q4");
    assert_eq!(view["data"]["userQueue"], json!(["q4"]));
    assert_eq!(view["data"]["contextQueue"], json!(["q3"]));
    assert_eq!(view["data"]["contextTitleKey"], "queue.fromAlbum");

    let same = ask(
        json!({ "domain": "octave", "type": "queueApply", "queue": queue, "gesture": { "type": "remove", "uid": "absent" } }),
    );
    assert_eq!(same["data"]["outcome"], "unchanged");
    assert_eq!(same["data"]["queue"], Value::Null);

    let saved = ask(
        json!({ "domain": "octave", "type": "resumeSave", "queue": queue, "hasCurrent": true, "positionMs": 61_000.4 }),
    );
    assert_eq!(saved["data"]["positionMs"], 61_000);
    let revived = ask(json!({ "domain": "octave", "type": "resumeRevive", "saved": saved["data"] }));
    assert_eq!(revived["data"]["revived"]["queue"]["items"][0]["uid"], "r1");
    assert_eq!(
        revived["data"]["restoredAtMs"], 0,
        "au-delà de la durée, le titre reprend au début"
    );
    assert_eq!(revived["data"]["uids"]["reviveSeq"], 4);
}

#[test]
fn a_shuffle_without_given_draws_uses_the_core_generator() {
    let tracks: Vec<Value> = (0..50).map(|i| track(&i.to_string())).collect();
    let created = ask(
        json!({ "domain": "octave", "type": "queueCreate", "tracks": tracks, "startIndex": 5, "options": { "shuffle": true } }),
    );
    let items = created["data"]["queue"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 50);
    assert_eq!(
        items[0]["track"]["key"], "jf:5",
        "en aléatoire, le titre choisi d'abord"
    );
    let in_order = items
        .iter()
        .enumerate()
        .skip(1)
        .all(|(i, item)| item["uid"] == format!("q{}", crate::octave::js::base36(i as u64 + 1)));
    assert!(!in_order, "la suite est battue");
}

#[test]
fn playability_and_refusals_cross_as_closed_words() {
    let told = ask(json!({
        "domain": "octave", "type": "trackPlayability",
        "track": { "key": "ext:demo:1", "title": "t", "artists": [], "playable": "no", "playableReason": "futureWord" },
        "actions": { "canLike": true, "canAddToPlaylist": false, "liked": false },
    }));
    assert_eq!(
        told["data"]["playability"],
        json!({ "state": "unplayable", "reason": "other", "greyed": true })
    );
    assert_eq!(told["data"]["notice"]["gestures"], json!(["like"]));

    let kept = ask(
        json!({ "domain": "octave", "type": "trackPlayability", "track": { "key": "ext:demo:1", "unavailable": "notPublic" }, "env": { "kept": ["ext:demo:1"] } }),
    );
    assert_eq!(kept["data"]["unavailable"], false);
    assert_eq!(kept["data"]["notice"], Value::Null);

    let refused = ask(
        json!({ "domain": "octave", "type": "queueApply", "queue": { "items": [], "original": [], "cursor": -1, "shuffle": false, "repeat": "off", "contextId": null } }),
    );
    assert_eq!(
        refused,
        json!({ "status": "refused", "code": "octave_gesture_missing" })
    );
    let unreadable = ask(json!({ "domain": "octave", "type": "queueApply", "queue": "nope" }));
    assert_eq!(unreadable, json!({ "status": "refused", "code": "invalid_intent" }));
}
