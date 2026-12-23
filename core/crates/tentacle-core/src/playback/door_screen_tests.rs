//! Les règles que lit l'écran du lecteur, éprouvées PAR LA PORTE.

use serde_json::{Value, json};

use super::door_testing::ask;

fn data(intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["type"], kind);
    reply["data"].clone()
}

#[test]
fn a_file_of_the_device_never_hears_of_the_outage() {
    let reaches = |origin: &str| data(json!({ "domain": "playback", "type": "outageReaches", "origin": origin }));
    assert_eq!((reaches("server"), reaches("device")), (json!(true), json!(false)));
    let gate = |origin: &str| {
        data(json!({ "domain": "playback", "type": "outageGateStateFor", "origin": origin, "state": "down" }))
    };
    assert_eq!((gate("server"), gate("device")), (json!("down"), json!("up")));
    let healthy = json!({ "state": "up", "since": 0, "outageSeenAt": null, "recoveries": 0, "recoveredAt": null });
    let received = ask(json!({ "domain": "library", "type": "jellyfinHealthReceived",
        "health": healthy, "state": "down", "since": 1000, "now": 1000 }));
    let health = received["data"]["health"].clone();
    let view = |origin: &str| {
        data(json!({ "domain": "playback", "type": "outageViewFor", "origin": origin, "health": health, "now": 2000 }))
    };
    assert_eq!(view("server")["phase"], "outage", "{received}");
    assert_eq!(
        (&view("device")["phase"], &view("device")["state"]),
        (&json!("none"), &json!("up"))
    );
}

#[test]
fn the_still_watching_player_keeps_its_cadence_and_its_session() {
    let cadence = data(json!({ "domain": "playback", "type": "stillWatchingCadence" }));
    assert_eq!(
        cadence,
        json!({ "tickMs": 1000.0, "reentryResetMs": 60000.0, "pointerThrottleMs": 1000.0 })
    );
    let counted = ask(json!({ "domain": "playback", "type": "stillWatchingStep", "now": 5000,
        "step": { "kind": "continue" } }))["data"]["session"]
        .clone();
    let reentry = |now: f64| {
        data(
            json!({ "domain": "playback", "type": "stillWatchingReentry", "now": now,
            "previous": { "session": counted, "closedAt": 10_000 } }),
        )
    };
    assert_eq!(reentry(70_000.0), counted);
    let fresh = data(json!({ "domain": "playback", "type": "stillWatchingReentry", "now": 0 }));
    assert_eq!(reentry(70_001.0), fresh);
    let counts = |last: Value, now: f64| {
        data(json!({ "domain": "playback", "type": "stillWatchingMoveCounts", "lastCounted": last, "now": now }))
    };
    assert_eq!(counts(Value::Null, 0.0), json!(true));
    assert_eq!(
        (counts(json!(100), 1099.0), counts(json!(100), 1100.0)),
        (json!(false), json!(true))
    );
}

#[test]
fn a_list_of_episodes_gets_its_codes_at_once() {
    let items = json!([{ "season": 2, "episode": 5 }, { "season": null, "episode": 7 }]);
    assert_eq!(
        data(json!({ "domain": "playback", "type": "episodeCodes", "items": items })),
        json!(["S2 · E5", "S? · E7"])
    );
    assert_eq!(
        data(json!({ "domain": "playback", "type": "episodeCodes", "items": items, "style": "padded" })),
        json!(["S02E05", "S00E07"])
    );
}

#[test]
fn the_player_knows_what_it_can_read_and_what_it_holds() {
    let kind = |item: Value| data(json!({ "domain": "playback", "type": "watchKind", "item": item }));
    assert_eq!(kind(json!({ "Type": "Movie" })), json!("playable"));
    assert_eq!(kind(json!({ "Type": "Series" })), json!("series"));
    assert_eq!(kind(json!({ "Type": "Season" })), json!("container"));
    let hold = |sources: Value| data(json!({ "domain": "playback", "type": "keepAwake", "sources": sources }));
    let music = json!({ "picture": false, "activity": { "kind": "playing" } });
    assert_eq!(hold(json!([music])), json!({ "hold": "system", "recheckInMs": null }));
    let paused = json!({ "picture": true, "activity": { "kind": "paused", "forMs": 1000 } });
    assert_eq!(
        hold(json!([music, paused])),
        json!({ "hold": "display", "recheckInMs": 299_000 })
    );
}

#[test]
fn the_bounds_of_a_setting_and_the_backoff_of_mpv_come_from_the_engine() {
    assert_eq!(
        data(json!({ "domain": "playback", "type": "beforeEndLimits" })),
        json!({ "maxRules": 12, "secondsMin": 5.0, "secondsMax": 300.0, "percentMin": 50.0, "percentMax": 100.0 })
    );
    let backoff = |hls: bool| data(json!({ "domain": "playback", "type": "mpvSeekBackoff", "isHls": hls }));
    assert_eq!(
        backoff(true),
        json!({ "option": "hr-seek-demuxer-offset", "seconds": 12.0 })
    );
    assert_eq!(backoff(false)["seconds"], json!(0.0));
}
