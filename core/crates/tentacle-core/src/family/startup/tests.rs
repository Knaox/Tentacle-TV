//! Le premier lancement par la PORTE : ses étapes d'après le serveur, une fois, et ce que « Reproposer »
//! du serveur y change.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("family");
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

fn picker(host: &TestHost, reset_at: Value) {
    let listing = json!({ "account": { "userId": TEST_USER_ID }, "currentProfileId": TEST_USER_ID, "pickerRequired": false,
        "profiles": [{ "userId": TEST_USER_ID, "name": "Knaoxtest", "kind": "owner", "personal": true, "hasPin": false, "promptsResetAt": reset_at }] });
    host.http.json(
        HttpMethod::Get,
        "/api/family/picker/profiles",
        200,
        &listing.to_string(),
    );
}

#[test]
fn a_profile_without_a_photo_is_asked_once_and_the_server_may_ask_again() {
    let host = TestHost::with_server_session();
    picker(&host, Value::Null);
    host.http
        .json(HttpMethod::Get, "/api/jellyfin/Users/Me", 200, r#"{"Id":"u"}"#);
    let first = ask(&host, json!({ "type": "firstRun" }));
    assert_eq!(first["subjectId"], TEST_USER_ID);
    assert!(
        first["steps"]
            .as_array()
            .is_some_and(|steps| steps.contains(&json!("photoSetup"))),
        "{first}"
    );
    ask(&host, json!({ "type": "firstRunStepDone", "step": "photoSetup" }));
    ask(&host, json!({ "type": "firstRunDone" }));
    assert_eq!(ask(&host, json!({ "type": "firstRun" }))["steps"], json!([]));
    // Déjà proposée pendant ce lancement : la galerie ne s'ouvre pas en plus.
    assert_eq!(
        ask(&host, json!({ "type": "avatarInvitation", "homeSeenMs": 60_000 })),
        json!({ "show": false, "againMs": null })
    );
    // « Reproposer » : la mémoire de ce profil s'oublie, une fois.
    picker(&host, json!("2126-01-01T00:00:00.000Z"));
    ask(&host, json!({ "type": "firstRun" }));
    let seen = host.platform.item("tentacle_first_run_seen").expect("la mémoire");
    assert_eq!(seen, "[]");
}

#[test]
fn nothing_falls_on_a_home_nobody_has_seen_yet() {
    let host = TestHost::with_server_session();
    picker(&host, Value::Null);
    host.http
        .json(HttpMethod::Get, "/api/jellyfin/Users/Me", 200, r#"{"Id":"u"}"#);
    assert_eq!(
        ask(&host, json!({ "type": "avatarInvitation", "homeSeenMs": 1_000 })),
        json!({ "show": false, "againMs": 5_000 })
    );
    assert_eq!(
        ask(&host, json!({ "type": "avatarInvitation", "homeSeenMs": 7_000 })),
        json!({ "show": true, "againMs": null })
    );
    ask(&host, json!({ "type": "avatarInvitationShown" }));
    assert_eq!(
        ask(&host, json!({ "type": "avatarInvitation", "homeSeenMs": 9_000 })),
        json!({ "show": false, "againMs": null })
    );
}
