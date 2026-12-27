//! « Moi » et ses réglages, PAR LA PORTE : ce qui existe dans chaque mode, ce qui s'écrit et sous quelle clé, et un
//! réglage changé hors ligne qui rejoint le compte.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

fn ask(host: &TestHost, kind: &str, mut fields: Value) -> Value {
    fields["domain"] = json!("accounts");
    fields["type"] = json!(kind);
    host.ask(fields)
}

#[test]
fn the_keys_and_the_texts_of_the_1_40_1_are_read_and_written_as_they_were() {
    let host = TestHost::with_server_session();
    for (key, value) in [
        ("tentacle_theme_mode", "auto"),
        ("tentacle_liquid_glass", "false"),
        ("tentacle_boot_sound", "0"),
        ("tentacle_video_engine", "mpv"),
        ("tentacle_prefer_system_atmos", "1"),
        ("tentacle_sub_scale", "1.2"),
        ("tentacle_sub_pos", "85"),
        ("tentacle_match_frame_rate", "0"),
        ("tentacle_offline_live_activity", "0"),
        ("tentacle_language", "en"),
    ] {
        host.platform.set_item(key, value);
    }
    let kept = ask(&host, "deviceSettings", json!({}))["data"].clone();
    assert_eq!(
        kept,
        json!({ "theme": "auto", "liquidGlass": false, "bootIntro": true, "bootSound": false, "language": "en",
            "player": "mpv", "preferSystemAtmos": true, "styledSubtitles": true, "subtitleScale": 1.2,
            "subtitlePosition": 85.0, "matchFrameRate": false, "notifyReady": true, "liveTransfers": false })
    );
    let set = |setting: &str, value: Value| {
        ask(
            &host,
            "deviceSettingSet",
            json!({ "change": { "setting": setting, "value": value } }),
        )
    };
    set("player", json!("auto"));
    assert_eq!(host.platform.item("tentacle_video_engine"), None);
    set("subtitleScale", json!(1.300_000_000_000_000_3));
    assert_eq!(host.platform.item("tentacle_sub_scale").as_deref(), Some("1.3"));
    set("subtitleScale", json!(1));
    assert_eq!(host.platform.item("tentacle_sub_scale").as_deref(), Some("1"));
    set("bootSound", json!(true));
    assert_eq!(host.platform.item("tentacle_boot_sound"), None);
    let last = set("theme", json!("light"));
    assert_eq!(host.platform.item("tentacle_theme_mode").as_deref(), Some("light"));
    assert_eq!(last["data"]["theme"], "light");
}

#[test]
fn a_new_phone_is_dark_with_large_subtitles_and_a_broken_value_is_no_choice() {
    let host = TestHost::with_server_session();
    host.platform.set_item("tentacle_sub_scale", "énorme");
    let kept = ask(&host, "deviceSettings", json!({}))["data"].clone();
    assert_eq!(kept["theme"], "dark");
    assert_eq!(kept["subtitleScale"], 1.6);
    assert_eq!(kept["language"], Value::Null);
}

#[test]
fn directly_on_a_jellyfin_nothing_of_a_tentacle_server_is_there() {
    let host = TestHost::with_direct_session();
    let here = ask(&host, "handheldHere", json!({ "facts": { "advancedPlayer": true } }))["data"].clone();
    assert_eq!(here["direct"], true, "{here}");
    let entries = here["entries"].as_object().expect("entrées");
    for id in [
        "support",
        "notifications",
        "invites",
        "sessions",
        "deleteAccount",
        "mediaLanguages",
        "trendingNow",
    ] {
        assert!(!entries.contains_key(id), "{id} : {here}");
    }
    for id in [
        "password",
        "theme",
        "intros",
        "subtitleSize",
        "about",
        "devices",
        "personalization",
    ] {
        assert!(entries.contains_key(id), "{id} : {here}");
    }
    assert_eq!(entries["theme"], "device");
    // Rien de tout cela ne se demande non plus.
    assert!(ask(&host, "handheldPush", json!({}))["data"].is_null());
}

/// Un compte dont le serveur répond, ou pas.
fn account(up: &Rc<Cell<bool>>, writes: &Rc<RefCell<Vec<Value>>>) -> TestHost {
    let host = TestHost::with_server_session();
    let (up, writes) = (up.clone(), writes.clone());
    let action = Rc::new(RefCell::new("button".to_owned()));
    host.http.handle(move |request| {
        if path_and_query(&request.url) != "/api/preferences/playback" {
            return None;
        }
        if !up.get() {
            return Some(Err(crate::host::TransportError::Unreachable));
        }
        if request.method == HttpMethod::Put {
            let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or_default();
            *action.borrow_mut() = body["intro"]["action"].as_str().unwrap_or_default().to_owned();
            writes.borrow_mut().push(body);
        }
        let answer = json!({ "stored": true, "settings": { "intro": { "action": *action.borrow() } } });
        Some(Ok(json_response(200, &answer.to_string())))
    });
    host
}

#[test]
fn a_choice_made_offline_is_kept_then_joins_the_account() {
    let (up, writes) = (Rc::new(Cell::new(true)), Rc::default());
    let host = account(&up, &writes);
    let read = |host: &TestHost| ask(host, "handheldPlayback", json!({}))["data"].clone();
    assert_eq!(read(&host)["intros"], "button");
    up.set(false);
    let set = ask(
        &host,
        "handheldPlaybackSet",
        json!({ "change": { "setting": "intros", "value": "auto" } }),
    );
    assert_eq!(
        (&set["data"]["intros"], &set["data"]["kept"]),
        (&json!("auto"), &json!(true)),
        "{set}"
    );
    // Le serveur se tait toujours : le choix est là.
    assert_eq!(read(&host)["intros"], "auto");
    assert!(writes.borrow().is_empty());
    up.set(true);
    let back = read(&host);
    assert_eq!(
        (&back["intros"], &back["kept"]),
        (&json!("auto"), &json!(false)),
        "{back}"
    );
    let sent = writes.borrow();
    assert_eq!(sent.len(), 1);
    // Un même geste règle l'intro et le résumé, et rien d'autre.
    assert_eq!(sent[0]["recap"]["action"], "auto");
    assert_eq!(sent[0]["outro"]["action"], "button");
}

#[test]
fn a_recommendation_setting_leaves_the_others_as_the_server_has_them() {
    let host = TestHost::with_server_session();
    let written: Rc<RefCell<Value>> = Rc::default();
    let log = written.clone();
    host.http.handle(move |request| {
        if path_and_query(&request.url) != "/api/preferences/reco" {
            return None;
        }
        if request.method == HttpMethod::Put {
            *log.borrow_mut() = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or_default();
        }
        let answer = json!({ "stored": true, "vigieAvailable": false, "settings": { "personalized": true,
            "includeVigie": false, "community": false, "shareHistory": true, "explorationBalance": 40,
            "providerFilter": [8, 337], "trendingNow": false } });
        Some(Ok(json_response(200, &answer.to_string())))
    });
    let context = host.context();
    let reco = host.block_on(super::reco::read(&context)).expect("lu").expect("là");
    assert_eq!(
        (reco.balance, reco.community, reco.outside_library),
        (40.0, false, None)
    );
    host.block_on(super::reco::set(
        &context,
        super::reco::HandheldRecoChange::Community(true),
    ))
    .expect("écrit");
    let body = written.borrow().clone();
    assert_eq!(body["community"], true);
    assert_eq!(body["providerFilter"], json!([8, 337]));
    assert_eq!(body["trendingNow"], false);
    assert!(body.get("vigieAvailable").is_none(), "{body}");
}
