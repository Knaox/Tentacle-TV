//! « Qui regarde ? » par la PORTE, dans les deux modes : une fois par lancement, le miroir d'abord,
//! le serveur qui impose encore, l'effet de chaque refus, l'app tuée sur le choix.

use serde_json::{Value, json};

use crate::accounts::direct::DEVICE_ACCOUNTS_KEY;
use crate::accounts::direct::door_tests::two_accounts;
use crate::host::testing::{TEST_SERVER_ID, TEST_USER_ID, TestHost};
use crate::host::{DeviceInfo, HttpMethod, Platform};

const PROFILES: &str = "/api/family/picker/profiles";
const SESSIONS: &str = "/api/family/picker/sessions";
const LEA: &str = "22222222222222222222222222222222";

fn who(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("family");
    host.ask(intent)
}

fn opening(host: &TestHost, wait: bool) -> Value {
    who(host, json!({ "type": "whoOpening", "wait": wait }))["data"].clone()
}

/// L'app relancée : la mémoire du lancement est neuve, la session d'avant vient d'être relue.
fn relaunched(host: &TestHost) {
    let context = host.context();
    context.with_state(|memory: &mut super::memory::WhoMemory| *memory = Default::default());
    let view = context.session.current().map(|session| session.view());
    super::session_seen(&context, view.as_ref());
}

/// La famille du compte d'essai et de Léa (invitée, un code).
fn listing(required: bool) -> String {
    json!({
        "account": { "userId": TEST_USER_ID }, "currentProfileId": TEST_USER_ID, "pickerRequired": required,
        "atLaunch": true, "launchPolicy": { "mode": "choice", "defaultOn": true },
        "profiles": [
            { "userId": TEST_USER_ID, "name": "Knaoxtest", "kind": "owner", "personal": true, "hasPin": false, "color": "violet", "lockedUntil": null, "imageTag": "a" },
            { "userId": LEA, "name": "Léa", "kind": "guest", "personal": false, "hasPin": true, "color": "teal", "lockedUntil": null, "imageTag": null },
        ],
    })
    .to_string()
}

fn with_family(required: bool) -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, PROFILES, 200, &listing(required));
    host
}

#[test]
fn the_question_stands_until_a_profile_is_chosen_then_never_again() {
    let host = with_family(true);
    // Rien de gardé : sans attendre, on ne sait pas ; l'écran redemande en attendant.
    assert_eq!(opening(&host, false)["known"], false);
    let asked = opening(&host, true);
    assert_eq!((&asked["asks"], &asked["follow"]), (&json!(true), &json!(false)));
    let lea = &asked["board"]["tiles"][1];
    assert_eq!((&lea["needsPin"], &lea["kind"]), (&json!(true), &json!("guest")));
    assert_eq!(lea["caption"]["key"], "family:kindGuest");
    // À l'ouverture personne n'est « en cours » : ni anneau, ni « Annuler » ; « Gérer » mène à SON profil.
    assert_eq!(asked["board"]["tiles"][0]["current"], false);
    assert_eq!(asked["board"]["canCancel"], false);
    assert_eq!(asked["board"]["manager"], TEST_USER_ID);

    let own = json!({ "personal": true, "profile": { "userId": TEST_USER_ID, "hasPin": false } });
    host.http.json(HttpMethod::Post, SESSIONS, 200, &own.to_string());
    let picked = who(&host, json!({ "type": "whoPick", "id": TEST_USER_ID }));
    assert_eq!(picked["data"], json!({ "kind": "opened", "switched": false }));
    assert_eq!(opening(&host, true)["asks"], false, "la question a sa réponse");
}

#[test]
fn the_mirror_decides_at_once_and_the_server_may_still_ask() {
    // Au lancement d'avant, le compte était seul : le miroir ne pose pas la question.
    let host = with_family(false);
    assert_eq!(who(&host, json!({ "type": "pickerProfiles" }))["status"], "ok");
    let kept = opening(&host, false);
    assert_eq!(
        (&kept["known"], &kept["asks"], &kept["follow"]),
        (&json!(true), &json!(false), &json!(true))
    );
    // Une famille est née depuis : le serveur l'impose encore, dans l'attente bornée, une fois.
    host.http.json(HttpMethod::Get, PROFILES, 200, &listing(true));
    let fresh = who(&host, json!({ "type": "whoFresh" }));
    assert_eq!(fresh["data"]["imposes"], true);
    assert_eq!(fresh["data"]["board"]["tiles"].as_array().map(Vec::len), Some(2));
    assert_eq!(who(&host, json!({ "type": "whoFresh" }))["data"]["imposes"], false);
}

#[test]
fn a_refusal_for_good_opens_the_app_at_once_next_time() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, PROFILES, 403, "{}");
    assert_eq!(opening(&host, true)["asks"], false);
    assert!(host.platform.item(super::LAUNCH_REFUSED_KEY).is_some());
}

#[test]
fn every_refusal_carries_its_effect() {
    let host = with_family(true);
    let wrong = json!({ "code": "family.pin_invalid", "message": "", "attemptsLeft": 3 });
    host.http.json(HttpMethod::Post, SESSIONS, 403, &wrong.to_string());
    let pick = json!({ "type": "whoPick", "id": LEA, "pin": "0000" });
    let refused = who(&host, pick.clone())["data"].clone();
    assert_eq!(
        (&refused["kind"], &refused["entry"]["phase"]),
        (&json!("pin"), &json!("wrong"))
    );
    assert_eq!(refused["message"]["key"], "profilePicker:pin.wrong");
    assert_eq!(refused["message"]["count"], 3);

    let locked = json!({ "code": "family.pin_locked", "message": "", "lockedUntil": "2126-11-12T15:15:00.000Z" });
    host.http.json(HttpMethod::Post, SESSIONS, 429, &locked.to_string());
    let refused = who(&host, pick.clone())["data"].clone();
    assert_eq!(
        (&refused["entry"]["phase"], &refused["reload"]),
        (&json!("locked"), &json!(true))
    );
    assert!(refused["message"]["untilMs"].as_i64().is_some_and(|until| until > 0));

    // Le serveur se tait : le pavé se rouvre vide, avec ses mots.
    host.http.json(HttpMethod::Post, SESSIONS, 503, "{}");
    let refused = who(&host, pick)["data"].clone();
    assert_eq!(
        (&refused["kind"], &refused["entry"]["digits"]),
        (&json!("offline"), &json!(""))
    );
}

#[test]
fn the_offer_says_who_is_watching_and_whether_one_may_change() {
    let host = with_family(true);
    let offer = who(&host, json!({ "type": "whoOffer" }))["data"].clone();
    assert_eq!((&offer["canSwitch"], &offer["proposes"]), (&json!(true), &json!(true)));
    assert_eq!(offer["face"]["name"], "Knaoxtest");
    assert!(
        offer["face"]["photoUrl"]
            .as_str()
            .is_some_and(|url| url.contains("tag=a"))
    );
    assert_eq!(offer["profileSession"], false);
    let off = who(&host, json!({ "type": "whoSetAsks", "on": false }))["data"].clone();
    assert_eq!(
        (&off["proposes"], &off["stayName"]),
        (&json!(false), &json!("Knaoxtest"))
    );
}

#[test]
fn a_phone_keeps_its_last_profile_in_its_own_memory() {
    let host = with_family(true);
    let own = json!({ "personal": true, "profile": { "userId": TEST_USER_ID, "hasPin": false } });
    host.http.json(HttpMethod::Post, SESSIONS, 200, &own.to_string());
    who(&host, json!({ "type": "whoPick", "id": TEST_USER_ID, "stay": true }));
    let last = host
        .platform
        .item("tentacle_mobile_profile_stay")
        .expect("le dernier choisi");
    assert!(last.contains(TEST_USER_ID));
    assert!(
        host.platform
            .item("tentacle_mobile_profile_launch")
            .is_some_and(|text| text.contains("\"stay\""))
    );
    assert_eq!(
        host.platform.item("tentacle_profile_launch_stay"),
        None,
        "la clé du bureau n'est pas la sienne"
    );
    let sent = host.http.last().expect("une requête");
    let body: Value = serde_json::from_slice(&sent.body.unwrap_or_default()).expect("du JSON");
    assert_eq!(body["platform"], "mobile");
}

#[test]
fn a_computer_keeps_the_choice_it_always_had() {
    let host = TestHost::with_server_session_prepared(|host| {
        host.platform.set_device(DeviceInfo {
            platform: Platform::Desktop,
            device_name: "Mac".to_owned(),
            client_name: "Tentacle TV - Desktop".to_owned(),
            app_version: "9.9.9".to_owned(),
        });
    });
    host.http.json(HttpMethod::Get, PROFILES, 200, &listing(true));
    let own = json!({ "personal": true, "profile": { "userId": TEST_USER_ID, "hasPin": false } });
    host.http.json(HttpMethod::Post, SESSIONS, 200, &own.to_string());
    who(&host, json!({ "type": "whoPick", "id": TEST_USER_ID }));
    assert_eq!(
        host.platform.item("tentacle_profile_launch_stay"),
        None,
        "case pas touchée : rien ne change"
    );
    who(&host, json!({ "type": "whoPick", "id": TEST_USER_ID, "stay": true }));
    assert!(host.platform.item("tentacle_profile_launch_stay").is_some());
    assert_eq!(host.platform.item("tentacle_mobile_profile_stay"), None);
}

#[test]
fn in_direct_two_accounts_ask_and_a_killed_app_asks_again() {
    let host = TestHost::with_direct_session();
    assert_eq!(opening(&host, true)["asks"], false, "un seul compte");

    let host = two_accounts();
    relaunched(&host);
    let asked = opening(&host, true);
    assert_eq!((&asked["asks"], &asked["leftSession"]), (&json!(true), &json!(true)));
    assert_eq!(asked["board"]["direct"], true);
    let current = || host.ask(json!({ "domain": "session", "type": "current" }))["data"].clone();
    assert_eq!(current(), json!(null), "la session relue s'est refermée");

    // L'app tuée ici : au lancement suivant, personne n'est connecté, la question se repose.
    relaunched(&host);
    let again = opening(&host, true);
    assert_eq!((&again["asks"], &again["leftSession"]), (&json!(true), &json!(false)));
    let key = again["board"]["tiles"][0]["id"].as_str().expect("une clé").to_owned();
    assert!(key.starts_with(TEST_SERVER_ID));
    let picked = who(&host, json!({ "type": "whoPick", "id": key }))["data"].clone();
    assert_eq!(picked["kind"], "opened");
    assert_eq!(current()["userId"], TEST_USER_ID);
    assert!(host.platform.item(DEVICE_ACCOUNTS_KEY).is_some());
}
