//! La reprise après incident et « Vous regardez encore ? », éprouvés PAR LA
//! PORTE : les cas communs avec le TypeScript y passent en JSON, comme un
//! client les enverrait, et la réponse doit dire ce que le TypeScript dit.

use serde_json::{Value, json};

use super::door_testing::{ask, replay, with_type};

#[test]
fn a_stalled_playback_gets_the_decision_of_the_typescript_rule() {
    replay(
        "playback/recovery.playbackRecovery.cases.json",
        7,
        |input| with_type("decideRecovery", input),
        |expected| expected["decision"].clone(),
    );
}

#[test]
fn a_slow_opening_says_its_hint_and_asks_for_a_probe() {
    replay(
        "playback/recovery.startupWait.cases.json",
        7,
        |input| with_type("decideStartupWait", input),
        Value::clone,
    );
}

#[test]
fn an_avplayer_error_is_sorted_into_its_family() {
    replay(
        "playback/recovery.playerErrors.cases.json",
        9,
        |input| {
            json!({
                "domain": "playback", "type": "classifyAvPlayerError",
                "code": input["code"], "text": input["text"], "loopback": input["loopback"],
            })
        },
        |expected| expected["kind"].clone(),
    );
}

#[test]
fn the_still_watching_setting_comes_back_whole_and_sane() {
    replay(
        "playback/stillWatching.settings.cases.json",
        4,
        // Le cas porte `raw` ; absent : `undefined` côté TypeScript — rien n'est envoyé.
        |input| with_type("normalizeStillWatchingSettings", input),
        Value::clone,
    );
}

#[test]
fn the_still_watching_timer_asks_then_resets_on_a_gesture() {
    let settings = json!({ "enabled": true, "afterMs": 10_000, "countdownMs": 4_000 });
    let mut session = Value::Null;
    // Dix secondes de lecture : la question se pose.
    for now in (0..=10_000).step_by(1_000) {
        let reply = ask(json!({
            "domain": "playback", "type": "stillWatchingStep", "session": session, "now": now,
            "step": { "kind": "tick", "input": { "now": now, "playing": true, "settings": settings } },
        }));
        assert_eq!(reply["status"], "ok", "{reply}");
        session = reply["data"]["session"].clone();
    }
    assert_eq!(session["phase"], "asking");
    assert_eq!(session["askedAt"], 10_000.0);
    // « Oui, je regarde » : le compteur repart de zéro.
    let reply = ask(json!({
        "domain": "playback", "type": "stillWatchingStep", "session": session, "now": 11_000,
        "step": { "kind": "continue" },
    }));
    assert_eq!(reply["data"]["changed"], true);
    assert_eq!(reply["data"]["session"]["phase"], "watching");
    assert_eq!(reply["data"]["session"]["watchedMs"], 0.0);
}
