//! Ce que le moteur écrit désormais seul pour le mobile : le serveur choisi, le compte relu, la photo
//! et la session d'un profil, la marque du direct qui ne vaut plus.

use super::*;
use crate::host::testing::{TEST_TOKEN, TEST_USER_ID};
use crate::session::store::token_mark;
use crate::session::{SessionMode, merge_fresh_user};

const GUEST_ID: &str = "33333333333333333333333333333333";

fn ask(host: &TestHost, intent: Value) -> Value {
    host.ask(intent)
}

fn session(kind: &str) -> Value {
    json!({ "domain": "session", "type": kind })
}

/// La réponse du serveur au choix du profil d'un autre.
fn picked_guest() -> Value {
    json!({ "personal": false, "token": "jeton.de-profil.factice", "user": { "id": GUEST_ID, "name": "Lea" },
        "profile": { "userId": GUEST_ID, "name": "Lea", "kind": "guest", "color": "violet", "imageTag": "t1", "hasPin": false } })
}

fn in_guest_profile() -> TestHost {
    let host = TestHost::with_server_session();
    let answer = ask(
        &host,
        json!({ "domain": "session", "type": "openProfile", "picked": picked_guest() }),
    );
    assert_eq!(answer["data"], true, "{answer}");
    host
}

#[test]
fn the_chosen_server_is_kept_before_any_sign_in() {
    let host = TestHost::new();
    let set = |url: &str| {
        ask(
            &host,
            json!({ "domain": "session", "type": "setServer", "serverUrl": url }),
        )
    };
    assert_eq!(set(" https://tentacle.test/ ")["data"], "https://tentacle.test");
    assert_eq!(
        host.platform.item("tentacle_server_url").as_deref(),
        Some("https://tentacle.test")
    );
    assert!(host.context().session.current().is_none());
    assert_eq!(set("  ")["code"], "invalid_url");
}

#[test]
fn a_whole_answer_replaces_the_account_and_a_partial_one_only_its_name() {
    let stored = json!({ "Id": "u", "Name": "Avant", "PrimaryImageTag": "t1", "Policy": { "IsAdministrator": true } });
    let whole = json!({ "Id": "u", "Name": "Après", "Configuration": {} });
    let merged = merge_fresh_user(&stored, &whole).unwrap();
    assert_eq!(merged["Name"], "Après");
    assert_eq!(merged.get("PrimaryImageTag"), None, "la photo retirée disparaît");
    assert_eq!(merged["Policy"]["IsAdministrator"], true, "les droits connus restent");
    let partial = merge_fresh_user(&stored, &json!({ "Id": "u", "Name": "Après" })).unwrap();
    assert_eq!(partial["PrimaryImageTag"], "t1");
    assert_eq!(partial["Name"], "Après");
    assert_eq!(merge_fresh_user(&stored, &json!({ "Id": "autre", "Policy": {} })), None);
    assert_eq!(merge_fresh_user(&stored, &json!("x")), None);
}

#[test]
fn reading_the_account_again_writes_only_what_changed_and_never_restarts_the_session() {
    let host = TestHost::with_server_session();
    host.settle();
    let events = session_events(&host);
    let me = |tag: &str, seen: &str| {
        json!({ "Id": TEST_USER_ID, "Name": "Knaoxtest", "PrimaryImageTag": tag, "LastActivityDate": seen,
            "Policy": { "IsAdministrator": true } })
        .to_string()
    };
    host.http.json(
        HttpMethod::Get,
        "/api/jellyfin/Users/Me",
        200,
        &me("neuve", "2026-12-26"),
    );
    let config_reads = host.http.count(HttpMethod::Get, "/api/config");
    assert_eq!(
        ask(&host, session("refreshUser"))["data"],
        json!({ "changed": true, "photoChanged": true, "confirmed": true })
    );
    assert!(
        host.platform
            .item("tentacle_user")
            .unwrap()
            .contains(r#""PrimaryImageTag":"neuve""#)
    );
    let told = events.borrow().last().cloned().unwrap();
    assert_eq!(
        (told["type"].clone(), told["session"]["isAdmin"].clone()),
        (json!("changed"), json!(true))
    );

    // Seul un horodatage a bougé : rien ne s'écrit, rien ne se dit.
    let before = events.borrow().len();
    host.http.json(
        HttpMethod::Get,
        "/api/jellyfin/Users/Me",
        200,
        &me("neuve", "2026-12-27"),
    );
    assert_eq!(ask(&host, session("refreshUser"))["data"]["changed"], false);
    assert_eq!(events.borrow().len(), before);
    host.settle();
    assert_eq!(
        host.http.count(HttpMethod::Get, "/api/config"),
        config_reads,
        "ni capacités ni route relues"
    );

    // Une panne ne touche à rien.
    host.http.json(HttpMethod::Get, "/api/jellyfin/Users/Me", 503, "{}");
    assert_eq!(ask(&host, session("refreshUser"))["status"], "refused");
    assert!(host.context().session.current().is_some());
    assert_eq!(ask(&TestHost::new(), session("refreshUser"))["code"], "no_session");
}

#[test]
fn opening_a_profile_switches_the_session_and_its_photo_follows_the_list() {
    let host = in_guest_profile();
    let current = host.context().session.current().unwrap();
    assert_eq!(
        (current.user.id.as_str(), current.mode),
        (GUEST_ID, SessionMode::Server)
    );
    let stash = host.platform.item("tentacle_account_session").unwrap();
    assert!(
        stash.contains(TEST_TOKEN),
        "la session du compte attend dans la réserve"
    );

    let photo = |tag: Value| {
        ask(
            &host,
            json!({ "domain": "session", "type": "setPhoto", "imageTag": tag }),
        )["data"]
            .clone()
    };
    assert_eq!(photo(json!("t2")), true);
    assert_eq!(photo(json!("t2")), false, "la même : rien");
    for key in ["tentacle_user", "tentacle_profile_session"] {
        assert!(host.platform.item(key).unwrap().contains(r#""t2""#), "{key}");
    }
    assert_eq!(photo(Value::Null), true);
    assert!(!host.platform.item("tentacle_user").unwrap().contains("PrimaryImageTag"));

    // Son propre profil depuis celui d'un autre : la session du compte revient.
    let own = json!({ "personal": true });
    let back = ask(
        &host,
        json!({ "domain": "session", "type": "openProfile", "picked": own.clone() }),
    );
    assert_eq!(back["data"], true, "{back}");
    assert_eq!(host.context().session.user_id().as_deref(), Some(TEST_USER_ID));
    // Et depuis sa propre session : rien ne bascule.
    let stay = ask(
        &host,
        json!({ "domain": "session", "type": "openProfile", "picked": own }),
    );
    assert_eq!(stay["data"], false);
}

#[test]
fn a_profile_the_server_ends_gives_the_session_back_without_the_kept_credentials() {
    let host = in_guest_profile();
    host.platform.set_item(
        "tentacle_credentials",
        r#"{"username":"Knaoxtest","password":"mot-de-passe"}"#,
    );
    host.http.replay("tentacle/auth_refresh.invalid.json");
    host.http.replay("tentacle/auth_login.ok.json");
    let events = session_events(&host);
    assert_eq!(ask(&host, session("validate"))["data"], "profileEnded");
    assert_eq!(host.context().session.user_id().as_deref(), Some(TEST_USER_ID));
    assert_eq!(
        host.http.count(HttpMethod::Post, "/api/auth/login"),
        0,
        "aucune reconnexion"
    );
    assert_eq!(host.platform.item("tentacle_profile_session"), None);
    let told: Vec<Value> = events.borrow().iter().map(|event| event["type"].clone()).collect();
    assert_eq!(
        told,
        ["profileEnded", "changed"],
        "« Qui regarde ? » avant la session du compte"
    );
}

/// Le jeton refusé écran verrouillé : ce qui ne se lit pas n'est pas « absent ». Ni déconnexion, ni
/// identifiants effacés, ni compte ouvert à la place d'un profil ; déverrouillé, tout se tranche.
#[test]
fn a_locked_phone_never_signs_out() {
    let host = TestHost::with_server_session();
    host.platform.set_item(
        "tentacle_credentials",
        r#"{"username":"Knaoxtest","password":"mot-de-passe"}"#,
    );
    host.platform.lock_items(&["tentacle_credentials"]);
    host.http.replay("tentacle/auth_refresh.invalid.json");
    assert_eq!(ask(&host, session("validate"))["data"], "unreachable");
    assert!(host.context().session.current().is_some());
    assert!(host.platform.item("tentacle_credentials").is_some());

    host.platform.lock_items(&[]);
    host.http.replay("tentacle/auth_refresh.invalid.json");
    host.http.replay("tentacle/auth_login.ok.json");
    assert_eq!(ask(&host, session("validate"))["data"], "ok");

    let host = in_guest_profile();
    host.platform.lock_items(&["tentacle_profile_session"]);
    host.http.replay("tentacle/auth_refresh.invalid.json");
    assert_eq!(ask(&host, session("validate"))["data"], "unreachable");
    assert_eq!(host.context().session.user_id().as_deref(), Some(GUEST_ID));
}

#[test]
fn leaving_from_a_profile_tells_the_server_for_the_account_and_leaves_no_secret_behind() {
    for leaving in ["logout", "changeServer"] {
        let host = in_guest_profile();
        host.http.replay("tentacle/auth_logout.ok.json");
        assert_eq!(ask(&host, session(leaving))["status"], "ok");
        for key in ["tentacle_token", "tentacle_profile_session", "tentacle_account_session"] {
            assert_eq!(host.platform.item(key), None, "{leaving} : {key}");
        }
        let goodbyes: Vec<String> = host
            .http
            .requests()
            .into_iter()
            .filter(|request| request.url.ends_with("/api/auth/logout"))
            .filter_map(|request| request.header_value("Authorization").map(str::to_owned))
            .collect();
        let expected: Vec<String> = match leaving {
            // Le serveur coupe les profils de l'appareil, au nom du compte ; jamais au nom du profil.
            "logout" => vec![format!("Bearer {TEST_TOKEN}")],
            _ => Vec::new(),
        };
        assert_eq!(goodbyes, expected, "{leaving}");
    }
    // Hors d'un profil, le mobile ne prévient personne, comme avant.
    let host = TestHost::with_server_session();
    ask(&host, session("logout"));
    assert_eq!(host.http.count(HttpMethod::Post, "/api/auth/logout"), 0);
}

#[test]
fn a_refused_sign_in_says_why_before_it_answers() {
    let host = TestHost::new();
    host.http.json(
        HttpMethod::Post,
        "/api/auth/login",
        403,
        r#"{"message":"Trop d'appareils","code":"account_max_sessions","maxSessions":3}"#,
    );
    let events = session_events(&host);
    let login = json!({ "domain": "session", "type": "loginServer", "serverUrl": "https://tentacle.test",
        "username": "Knaoxtest", "password": "mot-de-passe" });
    assert_eq!(ask(&host, login)["code"], "account_refused");
    let told = events.borrow().last().cloned().unwrap();
    assert_eq!(
        (told["type"].clone(), told["status"].clone()),
        (json!("loginRefused"), json!(403))
    );
    assert_eq!(told["refusal"]["code"], "account_max_sessions");
    assert_eq!(told["refusal"]["maxSessions"].as_f64(), Some(3.0));
}

#[test]
fn a_direct_mark_does_not_outlive_its_token() {
    let host = TestHost::with_direct_session();
    ask(&host, session("restore"));
    assert_eq!(
        host.context().session.mode(),
        Some(SessionMode::Direct),
        "une marque sans empreinte se croit"
    );

    let mark = |token: &str| {
        json!({ "baseUrl": "https://jellyfin.test", "serverId": null, "deviceId": "d1", "tokenMark": token_mark(token) })
            .to_string()
    };
    host.platform.set_item("tentacle_direct_session", &mark(TEST_TOKEN));
    ask(&host, session("restore"));
    assert_eq!(host.context().session.mode(), Some(SessionMode::Direct));

    // Une app d'avant la connexion directe est passée par là : son serveur, son jeton, notre vieille marque.
    host.platform.set_item("tentacle_token", "jeton-d-un-serveur-tentacle");
    host.platform.set_item("tentacle_server_url", "https://tentacle.test");
    let restored = ask(&host, session("restore"));
    assert_eq!(restored["data"]["mode"], "server", "{restored}");
    assert_eq!(restored["data"]["serverUrl"], "https://tentacle.test");
}
