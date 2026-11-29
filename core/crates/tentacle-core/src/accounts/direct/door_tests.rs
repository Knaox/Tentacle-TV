//! Le mode direct par la PORTE, sur l'hôte de doublures : le document dans le
//! stockage de l'app, les secrets au coffre, la session qui bascule.

use serde_json::{Value, json};

use super::door::{DirectAccountsIntent, handle_direct};
use super::tests::TestHasher;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_ID, TEST_TOKEN, TEST_USER_ID, TestHost};

pub(super) const LEA: &str = "22222222222222222222222222222222";
pub(super) const VAULT_TEST: &str =
    "tentacle_account_token:00000000000000000000000000000000:11111111111111111111111111111111";
pub(super) const VAULT_LEA: &str =
    "tentacle_account_token:00000000000000000000000000000000:22222222222222222222222222222222";

pub(super) fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("accounts");
    host.ask(intent)
}

pub(super) fn account(user_id: &str) -> Value {
    json!({ "serverId": TEST_SERVER_ID, "userId": user_id })
}

/// Une seconde connexion directe sur le même appareil : Léa, administratrice.
pub(super) fn sign_in_lea(host: &TestHost) {
    let answer = json!({ "User": { "Id": LEA, "Name": "Léa", "PrimaryImageTag": "photo", "Policy": { "IsAdministrator": true } },
        "AccessToken": "jeton-de-lea", "ServerId": TEST_SERVER_ID });
    host.http
        .json(HttpMethod::Post, "/Users/AuthenticateByName", 200, &answer.to_string());
    let login = host.ask(json!({ "domain": "session", "type": "loginDirect", "baseUrl": TEST_JELLYFIN_URL, "username": "Léa", "password": "x" }));
    assert_eq!(login["data"]["userId"], LEA, "{login}");
}

/// Deux comptes mémorisés : celui de la session de test, puis Léa (ouverte).
pub(super) fn two_accounts() -> TestHost {
    let host = TestHost::with_direct_session();
    assert_eq!(ask(&host, json!({ "type": "directRemember" }))["status"], "ok");
    sign_in_lea(&host);
    assert_eq!(ask(&host, json!({ "type": "directRemember" }))["status"], "ok");
    host
}

#[test]
fn a_direct_sign_in_is_remembered_with_its_secret_in_the_vault() {
    let host = TestHost::with_direct_session();
    // La SESSION a retenu son compte en s'ouvrant (F-24) : aucun écran n'a eu à le dire.
    let opened = ask(&host, json!({ "type": "directState" }));
    assert_eq!(
        (&opened["status"], &opened["type"]),
        (&json!("ok"), &json!("directState"))
    );
    assert_eq!(
        opened["data"]["launch"],
        json!({ "kind": "resume", "account": account(TEST_USER_ID) })
    );
    // Ce cœur sait garder un code PIN local (empreinte scrypt).
    assert_eq!(opened["data"]["localPinAvailable"], true);

    let remembered = ask(&host, json!({ "type": "directRemember" }));
    assert_eq!(
        remembered["data"]["launch"],
        json!({ "kind": "resume", "account": account(TEST_USER_ID) })
    );
    // Le document ne porte ni jeton ni secret ; le coffre garde de quoi rouvrir le compte.
    let stored = host.platform.item("tentacle_device_accounts").expect("le document");
    assert!(!stored.contains(TEST_TOKEN));
    let secret: Value = serde_json::from_str(&host.platform.secret(VAULT_TEST).expect("le secret")).expect("du JSON");
    assert_eq!(
        (&secret["token"], &secret["user"]["Id"]),
        (&json!(TEST_TOKEN), &json!(TEST_USER_ID))
    );
    assert!(secret["deviceId"].as_str().is_some_and(|id| !id.is_empty()));
}

#[test]
fn choosing_an_account_makes_it_the_session() {
    let host = two_accounts();
    let state = ask(&host, json!({ "type": "directState" }));
    assert_eq!(state["data"]["launch"], json!({ "kind": "picker" }));
    let names: Vec<&str> = state["data"]["picker"]["profiles"]
        .as_array()
        .expect("des tuiles")
        .iter()
        .filter_map(|tile| tile["name"].as_str())
        .collect();
    assert_eq!(names, vec!["Knaoxtest", "Léa"]);
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "current" }))["data"]["userId"],
        LEA
    );

    // Choisir le premier compte, case cochée : il devient la session, avec SON jeton et SON identité.
    let opened = ask(
        &host,
        json!({ "type": "directOpen", "account": account(TEST_USER_ID), "remember": true }),
    );
    assert_eq!(opened["data"]["refusal"], json!(null));
    assert_eq!(opened["data"]["launch"]["kind"], "resume");
    let current = host.ask(json!({ "domain": "session", "type": "current" }));
    assert_eq!(
        (&current["data"]["userId"], &current["data"]["isAdmin"]),
        (&json!(TEST_USER_ID), &json!(false))
    );
    assert_eq!(host.platform.item("tentacle_token").as_deref(), Some(TEST_TOKEN));
    host.http.json(HttpMethod::Get, "/Users/Me", 200, "{}");
    let context = host.context();
    host.block_on(context.jellyfin().expect("une session").get::<Value>("/Users/Me", &[]))
        .expect("répondu");
    let headers = host.http.last().expect("une requête").headers;
    let authorization = headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("authorization"))
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    assert!(
        authorization.contains(TEST_TOKEN) && !authorization.contains("jeton-de-lea"),
        "{authorization}"
    );

    // « Changer de profil » : plus de session ; les deux jetons restent au coffre.
    let left = ask(&host, json!({ "type": "directLeave" }));
    assert_eq!(left["data"]["launch"], json!({ "kind": "picker" }));
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "current" }))["data"],
        json!(null)
    );
    assert_eq!(host.platform.item("tentacle_token"), None);
    assert!(host.platform.secret(VAULT_TEST).is_some() && host.platform.secret(VAULT_LEA).is_some());
}

#[test]
fn forgetting_an_account_empties_the_vault_and_tells_jellyfin() {
    let host = two_accounts();
    host.http.json(HttpMethod::Post, "/Sessions/Logout", 204, "");
    let before = host.http.count(HttpMethod::Post, "/Sessions/Logout");
    let forgotten = ask(&host, json!({ "type": "directForget", "account": account(LEA) }));
    assert_eq!(
        forgotten["data"]["picker"]["profiles"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(host.platform.secret(VAULT_LEA), None);
    assert_eq!(host.http.count(HttpMethod::Post, "/Sessions/Logout"), before + 1);
    // C'était la session en cours : elle se referme. L'autre compte se rouvre toujours.
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "current" }))["data"],
        json!(null)
    );
    let opened = ask(&host, json!({ "type": "directOpen", "account": account(TEST_USER_ID) }));
    assert_eq!(opened["data"]["refusal"], json!(null));
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "current" }))["data"]["userId"],
        TEST_USER_ID
    );
}

#[test]
fn an_account_whose_secret_is_gone_does_not_open() {
    let host = two_accounts();
    host.platform.set_secret(VAULT_TEST, "abîmé");
    let refused = ask(&host, json!({ "type": "directOpen", "account": account(TEST_USER_ID) }));
    assert_eq!(refused["data"]["refusal"], json!({ "kind": "unavailable" }));
    // Rien n'a bougé : Léa reste la session en cours.
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "current" }))["data"]["userId"],
        LEA
    );
}

#[test]
fn only_a_direct_session_remembers_accounts() {
    let nobody = ask(&TestHost::new(), json!({ "type": "directRemember" }));
    assert_eq!(nobody, json!({ "status": "refused", "code": "no_session" }));
    let server = ask(&TestHost::with_server_session(), json!({ "type": "directRemember" }));
    assert_eq!(server, json!({ "status": "refused", "code": "accounts_direct_only" }));
    // Sans coffre sur la plateforme : le compte n'est pas mémorisé (jamais un jeton hors du coffre),
    // et la session s'ouvre quand même.
    let host = TestHost::with_direct_session_prepared(|host| host.platform.without_vault());
    assert_eq!(
        ask(&host, json!({ "type": "directRemember" })),
        json!({ "status": "refused", "code": "host_unsupported" })
    );
    assert_eq!(host.platform.item("tentacle_device_accounts"), None);
}

#[test]
fn a_local_pin_set_through_the_door_is_kept_as_a_scrypt_fingerprint() {
    let host = TestHost::with_direct_session();
    ask(&host, json!({ "type": "directRemember" }));
    // Mal formé : refusé avant tout calcul, comme le serveur (`family.pin_format`).
    let malformed = ask(
        &host,
        json!({ "type": "directSetPin", "account": account(TEST_USER_ID), "next": "12" }),
    );
    assert_eq!(
        malformed["data"]["refusal"],
        json!({ "kind": "failed", "code": "family.pin_format" })
    );
    let set = ask(
        &host,
        json!({ "type": "directSetPin", "account": account(TEST_USER_ID), "next": "1234" }),
    );
    assert_eq!(
        (&set["data"]["refusal"], &set["data"]["picker"]["profiles"][0]["hasPin"]),
        (&json!(null), &json!(true))
    );
    // Le document garde l'empreinte au format du serveur, jamais le code.
    let stored: Value =
        serde_json::from_str(&host.platform.item("tentacle_device_accounts").expect("le document")).expect("du JSON");
    let verifier = stored["accounts"][0]["pin"]["verifier"]
        .as_str()
        .expect("une empreinte");
    assert!(
        verifier.starts_with("scrypt$32768$8$1$") && !verifier.contains("1234"),
        "{verifier}"
    );
}

#[test]
fn the_local_pin_travels_as_family_refusals() {
    let host = two_accounts();
    let context = host.context();
    let direct = |intent: Value| -> Value {
        let intent: DirectAccountsIntent = serde_json::from_value(intent).expect("une intention du mode direct");
        serde_json::to_value(
            host.block_on(handle_direct(&context, intent, Some(&TestHasher)))
                .expect("accepté"),
        )
        .expect("du JSON")
    };
    let set = direct(json!({ "type": "directSetPin", "account": account(TEST_USER_ID), "next": "1234" }));
    assert_eq!(
        (&set["refusal"], &set["localPinAvailable"]),
        (&json!(null), &json!(true))
    );
    assert_eq!(set["picker"]["profiles"][0]["hasPin"], true);
    assert!(
        !host
            .platform
            .item("tentacle_device_accounts")
            .expect("le document")
            .contains("1234")
    );

    assert_eq!(
        direct(json!({ "type": "directOpen", "account": account(TEST_USER_ID) }))["refusal"],
        json!({ "kind": "pinRequired" })
    );
    let wrong = direct(json!({ "type": "directOpen", "account": account(TEST_USER_ID), "pin": "0000" }));
    assert_eq!(wrong["refusal"]["kind"], "pinInvalid");
    assert_eq!(wrong["refusal"]["attemptsLeft"].as_f64(), Some(4.0));
    // L'essai raté est GARDÉ, et la session n'a pas bougé.
    assert!(
        host.platform
            .item("tentacle_device_accounts")
            .expect("le document")
            .contains("\"failures\":1")
    );
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "current" }))["data"]["userId"],
        LEA
    );
    let opened = direct(json!({ "type": "directOpen", "account": account(TEST_USER_ID), "pin": "1234" }));
    assert_eq!(opened["refusal"], json!(null));
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "current" }))["data"]["userId"],
        TEST_USER_ID
    );
}

#[test]
fn logging_out_signs_the_open_account_out_of_the_device() {
    // D-23 : déconnecté, le compte garde sa tuile « déconnecté » ; le rouvrir demande de se
    // connecter — jamais son jeton mort, que Jellyfin refuse (`jellyfin_unauthorized`).
    let host = two_accounts();
    host.http.json(HttpMethod::Post, "/Sessions/Logout", 204, "");
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "logout" }))["status"],
        "ok"
    );
    assert_eq!(host.platform.secret(VAULT_LEA), None);
    assert!(
        host.platform.secret(VAULT_TEST).is_some(),
        "l'autre compte reste ouvrable"
    );
    let state = ask(&host, json!({ "type": "directState" }));
    let profiles = state["data"]["picker"]["profiles"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let lea = profiles
        .iter()
        .find(|tile| tile["account"]["userId"] == LEA)
        .expect("sa tuile reste");
    assert_eq!((&lea["signedIn"], &lea["current"]), (&json!(false), &json!(false)));
    let opened = ask(&host, json!({ "type": "directOpen", "account": account(LEA) }));
    assert!(opened["data"]["signIn"].is_object(), "{opened}");
}
