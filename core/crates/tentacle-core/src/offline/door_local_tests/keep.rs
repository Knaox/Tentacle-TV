//! GARDER, par la porte : les droits lus chez le bon fournisseur (serveur
//! Tentacle ou Jellyfin en direct) puis photographiés, le verdict du serveur
//! qui cache un titre gardé, les gestes sur toute la file, et le miroir des
//! réglages que l'app lit en synchrone.

use serde_json::json;

use super::kit::{Bench, PROFILE, enter_profile, kept, original, source};
use crate::host::HttpMethod;

const TOY: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const PULP: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[test]
fn the_server_says_the_rights_and_they_are_photographed_for_offline() {
    let bench = Bench::server();
    bench.open(json!({}));
    let body = json!({ "downloads": true, "remuxDownloads": true, "lightDownloads": true, "audioConversion": true, "lightPresets": ["pmax", "p720"] });
    bench
        .host
        .http
        .json(HttpMethod::Get, "/api/downloads/capabilities", 200, &body.to_string());
    let live = bench.ask("keepCapabilities", json!({ "refresh": true }));
    assert_eq!(live["fromCache"], false);
    assert_eq!(live["capabilities"], body);
    // Hors ligne : la photo dit la même chose.
    let cached = bench.ask("keepCapabilities", json!({ "refresh": false }));
    assert_eq!(cached, json!({ "capabilities": body, "fromCache": true }));
}

#[test]
fn in_direct_the_rights_come_from_the_jellyfin_policy() {
    let bench = Bench::direct();
    bench.open(json!({}));
    let user = json!({ "Id": "x", "Policy": {
        "EnableContentDownloading": true, "EnableMediaConversion": false,
        "EnableVideoPlaybackTranscoding": true, "EnableAudioPlaybackTranscoding": true,
        "EnablePlaybackRemuxing": true, "EnableAllFolders": true,
    } });
    bench
        .host
        .http
        .json(HttpMethod::Get, "/Users/Me", 200, &user.to_string());
    let live = bench.ask("keepCapabilities", json!({ "refresh": true }));
    assert_eq!(
        live,
        json!({ "capabilities": {
            "downloads": true, "remuxDownloads": true, "lightDownloads": false, "audioConversion": true,
            "lightPresets": ["pmax"],
        }, "fromCache": false })
    );
}

#[test]
fn an_unreachable_provider_falls_back_to_the_photo_and_a_profile_sees_nothing() {
    let bench = Bench::server();
    bench.open(json!({}));
    // Rien n'a jamais été photographié, et le serveur ne répond pas : aucun droit.
    let nothing = bench.ask("keepCapabilities", json!({ "refresh": true }));
    assert_eq!(nothing["fromCache"], true);
    assert_eq!(nothing["capabilities"]["downloads"], false);
    let body = json!({ "downloads": true, "lightDownloads": false });
    bench
        .host
        .http
        .json(HttpMethod::Get, "/api/downloads/capabilities", 200, &body.to_string());
    assert_eq!(
        bench.ask("keepCapabilities", json!({ "refresh": true }))["capabilities"]["downloads"],
        true
    );
    enter_profile(&bench);
    let profile = bench.ask("keepCapabilities", json!({ "refresh": true }));
    assert_eq!(profile["capabilities"]["downloads"], false, "{PROFILE} ne garde rien");
}

#[test]
fn a_server_verdict_hides_a_kept_title_from_the_list_its_state_and_playback() {
    let bench = Bench::direct();
    bench.open(json!({}));
    kept(&bench, TOY, b"toy-story");
    kept(&bench, PULP, b"pulp-fiction");
    let user = crate::host::testing::TEST_USER_ID;
    let verdict = json!({ "visible": [TOY], "hidden": [PULP], "gone": [] });
    assert_eq!(
        bench.ask("recordOfflineVerdict", json!({ "identity": user, "verdict": verdict })),
        true
    );
    // Le même verdict une seconde fois ne change rien.
    assert_eq!(
        bench.ask("recordOfflineVerdict", json!({ "identity": user, "verdict": verdict })),
        false
    );
    let listed: Vec<String> = bench
        .ask("list", json!({}))
        .as_array()
        .expect("une liste")
        .iter()
        .map(|entry| entry["itemId"].as_str().expect("un titre").to_owned())
        .collect();
    assert_eq!(listed, vec![TOY.to_owned()]);
    assert_eq!(bench.state(PULP), json!(null));
    assert_eq!(source(&bench, PULP), json!(null));
    // Le droit rendu : le titre revient.
    let back = json!({ "visible": [TOY, PULP], "hidden": [], "gone": [] });
    assert_eq!(
        bench.ask("recordOfflineVerdict", json!({ "identity": user, "verdict": back })),
        true
    );
    assert_eq!(bench.state(PULP)["status"], "complete");
}

#[test]
fn pause_all_then_resume_all_touch_only_what_they_should() {
    let bench = Bench::server();
    bench.open(json!({}));
    let first = bench.keep(original(TOY, 9));
    bench.keep(original(PULP, 12));
    // Le premier est remis au pilote, le second attend sa place : les deux sont touchés.
    assert_eq!(bench.ask("pauseAll", json!({})), 2);
    // L'attente est en pause tout de suite ; le transfert en vol reçoit sa bascule…
    assert_eq!(bench.state(PULP)["status"], "paused");
    assert_eq!(bench.state(PULP)["pausedByUser"], true);
    let signals = bench.events();
    assert!(
        signals
            .iter()
            .any(|event| event["type"] == "signal" && event["fileId"] == first),
        "{signals:?}"
    );
    // …et ne passe en pause qu'au rapport du pilote.
    bench.outcome(first, json!({ "kind": "paused", "bytesKnown": 3 }));
    assert_eq!(bench.state(TOY)["status"], "paused");
    assert_eq!(bench.ask("resumeAll", json!({})), 2);
    assert_ne!(bench.state(PULP)["status"], "paused");
}

#[test]
fn every_setting_comes_back_at_once_for_the_app_mirror() {
    let bench = Bench::direct();
    assert_eq!(
        bench.reply("settingsAll", json!({})),
        json!({ "status": "refused", "code": "offline_closed" })
    );
    bench.open(json!({}));
    bench.ask("settingSet", json!({ "key": "wifi_only", "value": "0" }));
    bench.ask(
        "settingSet",
        json!({ "key": "resume-token:media/a.part", "value": "jeton-factice" }),
    );
    let all = bench.ask("settingsAll", json!({}));
    assert_eq!(all["wifi_only"], "0");
    assert_eq!(all["resume-token:media/a.part"], "jeton-factice");
}
