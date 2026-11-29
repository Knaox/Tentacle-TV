//! La part de l'administrateur de « Jumeler votre TV » : la lecture des réponses du serveur (pur)
//! et les gestes, sur l'hôte de doublures.

use serde_json::json;

use super::{
    ProvisioningOutcome, admin_devices_of, provisioning, provisioning_body, provisioning_of, revoke_any_device,
    set_provisioning,
};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

#[test]
fn every_device_says_its_account_and_dates_never_a_token() {
    let list = json!([
        { "id": "d1", "name": "Salon", "username": "lea", "jellyfinUserId": "u1",
          "lastSeen": "2026-11-20T10:00:00.000Z", "createdAt": "2026-11-01T08:00:00.000Z" },
        { "name": "sans identifiant" },
        { "id": "", "name": "vide" },
    ]);
    let devices = admin_devices_of(&list);
    assert_eq!(devices.len(), 1);
    assert_eq!(
        (devices[0].name.as_str(), devices[0].username.as_str()),
        ("Salon", "lea")
    );
    assert_eq!(devices[0].last_seen_ms, Some(1_795_168_800_000));
    assert!(devices[0].created_ms.is_some());
    assert!(admin_devices_of(&json!({})).is_empty());
}

#[test]
fn the_provisioning_state_is_read_and_an_empty_date_is_none() {
    let state = provisioning_of(&json!({
        "code": "ABCDEFGH2345", "enabled": true, "expiresAt": "2026-12-01T00:00:00.000Z",
        "account": "testeur", "publicUrl": "https://tv.example.com"
    }))
    .expect("un état");
    assert!(state.enabled);
    assert_eq!(state.expires_at.as_deref(), Some("2026-12-01T00:00:00.000Z"));
    let bare = provisioning_of(&json!({ "code": "X", "expiresAt": null, "publicUrl": "" })).expect("un état");
    assert_eq!(
        (bare.enabled, bare.expires_at, bare.public_url.as_str()),
        (false, None, "")
    );
    assert_eq!(provisioning_of(&json!({ "enabled": true })), None);
}

#[test]
fn the_body_sends_the_date_only_to_enable_and_the_account_only_when_complete() {
    assert_eq!(
        provisioning_body(true, Some("2026-12-01T00:00:00.000Z"), Some("dedie"), Some("secret")),
        json!({ "enabled": true, "expiresAt": "2026-12-01T00:00:00.000Z", "username": "dedie", "password": "secret" })
    );
    assert_eq!(
        provisioning_body(false, Some("2026-12-01T00:00:00.000Z"), Some("dedie"), None),
        json!({ "enabled": false })
    );
    assert_eq!(
        provisioning_body(true, Some(""), Some(""), Some("x")),
        json!({ "enabled": true })
    );
}

#[test]
fn a_refusal_of_the_server_is_said_with_its_sentence() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Put,
        "/api/admin/provisioning",
        400,
        r#"{"message":"Une date d'expiration est requise pour activer le code"}"#,
    );
    let context = host.context();
    let outcome = host
        .block_on(async move { set_provisioning(&context, json!({ "enabled": true })).await })
        .expect("une issue");
    assert_eq!(
        outcome,
        ProvisioningOutcome::Refused {
            message: Some("Une date d'expiration est requise pour activer le code".to_owned())
        }
    );
}

#[test]
fn the_state_is_read_on_this_server() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/admin/provisioning",
        200,
        r#"{"code":"ABCDEFGH2345","enabled":false,"expiresAt":null,"account":"","publicUrl":""}"#,
    );
    let context = host.context();
    let outcome = host
        .block_on(async move { provisioning(&context).await })
        .expect("une issue");
    assert!(matches!(outcome, ProvisioningOutcome::State { state } if state.code == "ABCDEFGH2345" && !state.enabled));
}

#[test]
fn a_device_already_revoked_elsewhere_is_done_too_and_the_list_is_read_again() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Delete, "/api/pair/devices/d1", 404, "{}");
    host.http.json(
        HttpMethod::Get,
        "/api/pair/devices",
        200,
        r#"[{"id":"d2","name":"Chambre","username":"lea","lastSeen":"2026-11-20T10:00:00.000Z"}]"#,
    );
    let context = host.context();
    let devices = host
        .block_on(async move { revoke_any_device(&context, "d1").await })
        .expect("la liste");
    assert_eq!(devices.len(), 1);
    let deleted = host
        .http
        .requests()
        .iter()
        .any(|r| r.url.ends_with("/api/pair/devices/d1"));
    assert!(deleted);
}
