//! Les vignettes et le suivi de lecture, éprouvés PAR LA PORTE : les cas
//! communs avec le TypeScript y passent en JSON, comme un client les enverrait.

use serde_json::{Value, json};

use super::door_testing::{ask, ask_text, replay, with_type};

#[test]
fn a_position_gives_its_tile_in_the_sprite_sheet() {
    replay(
        "playback/trickplay.tile.cases.json",
        6,
        |input| with_type("trickplayTile", input),
        |expected| expected["tile"].clone(),
    );
}

#[test]
fn the_first_source_of_the_manifest_is_the_first_one_written() {
    // L'ordre des clés du manifeste décide de la source prise sans
    // `mediaSourceId` : la porte lit le TEXTE reçu, dans son ordre — « zz »
    // avant « aa », là où un tri des clés rendrait « aa ».
    let info = r#"{"Width":320,"Height":180,"TileWidth":10,"TileHeight":10,"ThumbnailCount":720,"Interval":10000,"Bandwidth":500000}"#;
    let manifest = format!(r#"{{"zz":{{"320":{info}}},"aa":{{"320":{info}}}}}"#);
    let pick = format!(r#"{{"domain":"playback","type":"pickTrickplayWidth","manifest":{manifest}}}"#);
    let reply: Value = serde_json::from_str(&ask_text(&pick)).expect("la réponse est du JSON");
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["mediaSourceId"], "zz");
    assert_eq!(reply["data"]["width"], 320.0);
    // La vignette de l'instant de reprise : 100 s → la onzième image.
    let sprite = format!(
        r#"{{"domain":"playback","type":"resumeSprite","manifest":{manifest},"positionTicks":1000000000,"mediaSourceId":"aa"}}"#
    );
    let reply: Value = serde_json::from_str(&ask_text(&sprite)).expect("la réponse est du JSON");
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["selection"]["mediaSourceId"], "aa", "{reply}");
    assert_eq!(
        (&reply["data"]["row"], &reply["data"]["col"]),
        (&json!(1.0), &json!(0.0))
    );
}

#[test]
fn a_title_says_where_to_resume_and_when_it_ends() {
    replay(
        "playback/tracking.resumeState.cases.json",
        8,
        |input| json!({ "domain": "playback", "type": "resumeState", "item": input }),
        Value::clone,
    );
    replay(
        "playback/tracking.endsAt.cases.json",
        8,
        |input| json!({ "domain": "playback", "type": "playbackEndsAt", "item": input["item"], "nowMs": input["now"] }),
        |expected| expected["time"].clone(),
    );
}

#[test]
fn a_stop_is_projected_patched_and_judged_like_typescript() {
    replay(
        "playback/tracking.stopProjection.cases.json",
        7,
        |input| json!({ "domain": "playback", "type": "projectStop", "stop": input }),
        |expected| expected["projection"].clone(),
    );
    replay(
        "playback/tracking.stopPatch.cases.json",
        6,
        |input| with_type("projectionPatch", input),
        |expected| expected["patch"].clone(),
    );
    replay(
        "playback/tracking.stopVerdict.cases.json",
        6,
        |input| with_type("judgeServerUserData", input),
        Value::clone,
    );
}

#[test]
fn a_cold_start_reopens_the_detail_of_what_was_playing() {
    let owner = json!({ "userId": "u1", "deviceId": "tv1" });
    let marker = json!({
        "itemId": "film", "owner": owner, "phase": "playing", "at": 1_794_499_940_000_i64, "playerId": "p1",
    });
    let fresh = ask(json!({
        "domain": "playback", "type": "coldStartLanding",
        "raw": marker.to_string(), "nowMs": 1_794_500_000_000_i64, "owner": owner,
    }));
    assert_eq!(fresh["data"], json!({ "kind": "detail", "itemId": "film" }), "{fresh}");
    // Sans marqueur relu : l'arrivée ordinaire.
    let none = ask(json!({ "domain": "playback", "type": "coldStartLanding", "nowMs": 1_794_500_000_000_i64 }));
    assert_eq!(none["status"], "ok");
    assert_ne!(none["data"]["kind"], "detail");
}
