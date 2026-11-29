//! Les passages, éprouvés PAR LA PORTE : ce qu'un lecteur enchaîne pendant
//! une lecture — réglages, passages du titre, candidat au saut, enchaînement.

use serde_json::{Value, json};

use super::door_testing::ask;

fn data(intent: Value) -> Value {
    let reply = ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

fn intro() -> Value {
    json!({
        "type": "Intro", "startMs": 10_000, "endMs": 70_000, "source": "jellyfin",
        "endsAtMediaEnd": false, "hasContentAfter": true,
    })
}

#[test]
fn a_title_without_any_source_has_no_segment_and_says_so_in_the_server_shape() {
    let segments = data(json!({
        "domain": "playback", "type": "resolveSegments", "itemId": "titre", "runtimeMs": 1_440_000,
        "sources": {}, "resolvedAt": "2026-11-12T17:00:00.000Z",
    }));
    assert_eq!(segments["itemId"], "titre");
    assert_eq!(segments["segments"], json!([]));
    assert_eq!(segments["libraryId"], Value::Null);
    // Ce que rend le serveur se relit tel quel ; autre chose est `null`, jamais une erreur.
    let parsed = data(json!({ "domain": "playback", "type": "parseSegments", "raw": segments }));
    assert_eq!(parsed["itemId"], "titre");
    let nothing = data(json!({ "domain": "playback", "type": "parseSegments", "raw": "pas une réponse" }));
    assert_eq!(nothing, Value::Null);
}

#[test]
fn an_intro_is_offered_inside_it_and_never_while_a_watch_together_room_is_not_ready() {
    let settings = data(json!({ "domain": "playback", "type": "defaultPlaybackSettings" }));
    // Un cache d'avant (un seul nombre de secondes) garde son choix, complété par les défauts.
    let old = data(json!({
        "domain": "playback", "type": "normalizePlaybackSettings", "raw": { "next": { "nextBeforeEndSeconds": 30 } },
    }));
    assert_eq!(
        old["next"]["beforeEndDefault"],
        json!({ "mode": "seconds", "value": 30.0 })
    );
    assert_eq!(old["intro"], settings["intro"]);
    let frame = |position_ms: i64, group_hold: bool| {
        json!({
            "domain": "playback", "type": "findSkipCandidate", "segments": [intro()], "positionMs": position_ms,
            "hasStarted": true, "isEpisode": true, "hasNextEpisode": true, "settings": settings,
            "groupHold": group_hold,
        })
    };
    let inside = data(frame(20_000, false));
    // Les genres de passage sont ceux de Jellyfin, à la majuscule près : ils traversent tels quels.
    assert_eq!(inside["segment"]["type"], "Intro");
    assert_eq!(inside["segment"]["endMs"], 70_000.0);
    // Avant et après le passage : rien.
    assert_eq!(data(frame(5_000, false)), Value::Null);
    assert_eq!(data(frame(90_000, false)), Value::Null);
    // Watch Together : aucun saut de passage avant « tous prêts ».
    assert_eq!(data(frame(20_000, true)), Value::Null);
}

#[test]
fn the_auto_next_engine_keeps_no_hidden_state_the_client_hands_it_back() {
    let idle = json!({
        "phase": "idle", "remainingMs": null, "armedMs": null, "dismissed": false, "finalDismissed": false,
        "countdownCanceled": false, "chained": false, "forItemId": null,
    });
    let config = json!({ "hasNextEpisode": true, "nextCountdown": true, "nextAutoPlay": true });
    let step = data(json!({
        "domain": "playback", "type": "decideAutoNext", "state": idle,
        "input": { "type": "item", "itemId": "episode-2" }, "config": config,
    }));
    assert_eq!(step["state"]["forItemId"], "episode-2");
    // L'état rendu se redonne tel quel au pas suivant.
    let next = data(json!({
        "domain": "playback", "type": "decideAutoNext", "state": step["state"],
        "input": { "type": "frame", "eligible": false, "ended": false, "elapsedMs": 250 }, "config": config,
    }));
    assert_eq!(next["state"]["forItemId"], "episode-2");
    assert!(next["effect"].is_object() || next["effect"].is_string() || next["effect"].is_null());
}
