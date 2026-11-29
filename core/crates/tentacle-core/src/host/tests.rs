//! Les services de la plateforme, éprouvés par la doublure (ce que voient les
//! domaines) puis par la VRAIE porte (ce que voit une app).

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::testing::TestHost;
use super::{DeviceInfo, HostError, HostRequest, Platform};

#[test]
fn todays_keys_are_read_and_written_under_their_names_and_formats() {
    let host = TestHost::new();
    // Une session laissée par l'app d'avant : chaîne brute et JSON.
    host.platform.set_item("tentacle_token", "jeton-d-avant");
    host.platform
        .set_item("tentacle_user", r#"{"Id":"u1","Name":"Knaoxtest"}"#);
    let services = host.context().services;

    let (token, user, missing, broken) = host.block_on(async {
        let token = services.store.get("tentacle_token").await;
        let user: Result<Option<Value>, _> = services.store.get_json("tentacle_user").await;
        let missing = services.store.get("tentacle_server_url").await;
        services
            .store
            .set("tentacle_device_id_jf", "{pas du json")
            .await
            .unwrap();
        let broken: Result<Option<Value>, _> = services.store.get_json("tentacle_device_id_jf").await;
        (token, user, missing, broken)
    });
    assert_eq!(token, Ok(Some("jeton-d-avant".to_owned())));
    assert_eq!(user, Ok(Some(json!({ "Id": "u1", "Name": "Knaoxtest" }))));
    assert_eq!(missing, Ok(None));
    assert_eq!(broken, Ok(None), "une valeur illisible vaut une clé absente");

    host.block_on(async {
        services
            .store
            .set_json("tentacle_user", &json!({ "Id": "u2", "Name": "Autre" }))
            .await
            .unwrap();
        services.store.remove("tentacle_token").await.unwrap();
    });
    // Le JSON écrit est celui de `JSON.stringify` : compact, sans espace.
    assert_eq!(
        host.platform.item("tentacle_user").as_deref(),
        Some(r#"{"Id":"u2","Name":"Autre"}"#)
    );
    assert_eq!(host.platform.item("tentacle_token"), None);
}

#[test]
fn the_vault_is_apart_from_the_app_storage_and_may_be_missing() {
    let host = TestHost::new();
    let services = host.context().services;
    host.block_on(services.vault.set("secret", "au coffre")).unwrap();
    assert_eq!(host.platform.secret("secret").as_deref(), Some("au coffre"));
    assert_eq!(host.platform.item("secret"), None, "le coffre n'est pas le stockage");

    host.platform.without_vault();
    assert_eq!(host.block_on(services.vault.get("secret")), Err(HostError::Unsupported));
    host.platform.fail(true);
    assert_eq!(host.block_on(services.store.get("x")), Err(HostError::Failed));
    assert_eq!(HostError::Unsupported.code(), "host_unsupported");
}

#[test]
fn the_device_is_asked_once_then_remembered() {
    let host = TestHost::new();
    let services = host.context().services;
    let first = host.block_on(services.device()).unwrap();
    assert_eq!(first.client_name, "Tentacle TV - Mobile");
    host.platform.set_device(DeviceInfo {
        platform: Platform::Tv,
        device_name: "Apple TV".to_owned(),
        client_name: "Tentacle TV - TV".to_owned(),
        app_version: "1.0.0".to_owned(),
    });
    assert_eq!(host.block_on(services.device()).unwrap(), first);
    let asked = host.platform.calls();
    assert_eq!(asked, vec![HostRequest::DeviceInfo]);
}

/// Une app de doublure : elle écoute le cœur et répond aux demandes `host`.
fn answering_app(host: &TestHost, answer: impl Fn(&Value) -> Option<Value> + 'static) -> Rc<RefCell<Vec<Value>>> {
    let seen: Rc<RefCell<Vec<Value>>> = Rc::default();
    let (sink, core, tasks) = (seen.clone(), host.core(), host.context().tasks);
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).expect("un évènement est du JSON");
        sink.borrow_mut().push(event.clone());
        let Some(result) = answer(&event["request"]) else {
            return;
        };
        let reply = json!({ "domain": "host", "type": "response", "id": event["id"], "result": result });
        let core = core.clone();
        // Comme une app : la réponse repart par la porte, plus tard.
        tasks.spawn(async move {
            core.dispatch(&reply.to_string()).await;
        });
    });
    seen
}

#[test]
fn through_the_door_the_core_asks_by_an_event_and_the_app_answers_by_an_intent() {
    let host = TestHost::through_the_door();
    let seen = answering_app(&host, |request| match request["kind"].as_str()? {
        "storageGet" => Some(json!({ "kind": "value", "value": "jeton" })),
        "storageSet" => Some(json!({ "kind": "done" })),
        "vaultGet" => Some(json!({ "kind": "failed", "code": "unsupported" })),
        "deviceInfo" => Some(json!({ "kind": "deviceInfo", "device": {
            "platform": "tv", "deviceName": "Apple TV", "clientName": "Tentacle TV - TV", "appVersion": "1.11.0"
        } })),
        _ => None,
    });
    let services = host.context().services;

    assert_eq!(
        host.block_on(services.store.get("tentacle_token")),
        Ok(Some("jeton".to_owned()))
    );
    assert_eq!(host.block_on(services.store.set("tentacle_token", "neuf")), Ok(()));
    assert_eq!(host.block_on(services.vault.get("x")), Err(HostError::Unsupported));
    assert_eq!(host.block_on(services.device()).unwrap().platform, Platform::Tv);
    assert_eq!(
        seen.borrow()[..2],
        [
            json!({ "domain": "host", "type": "request", "id": 1,
                    "request": { "kind": "storageGet", "key": "tentacle_token" } }),
            json!({ "domain": "host", "type": "request", "id": 2,
                    "request": { "kind": "storageSet", "key": "tentacle_token", "value": "neuf" } }),
        ]
    );
    assert_eq!(host.elapsed_ms(), 0, "une app qui répond ne fait attendre personne");
}

#[test]
fn an_app_that_never_answers_is_a_timeout_and_a_late_answer_is_declined() {
    let host = TestHost::through_the_door();
    answering_app(&host, |_| None);
    let services = host.context().services;
    assert_eq!(
        host.block_on(services.store.get("tentacle_token")),
        Err(HostError::Timeout)
    );
    assert_eq!(host.elapsed_ms(), 10_000);
    let late = host.ask(json!({ "domain": "host", "type": "response", "id": 1, "result": { "kind": "done" } }));
    assert_eq!(late["data"], json!({ "accepted": false }));
}

#[test]
fn a_core_nobody_listens_to_has_no_platform() {
    let host = TestHost::through_the_door();
    let services = host.context().services;
    assert_eq!(host.block_on(services.store.get("x")), Err(HostError::Unavailable));
    assert_eq!(host.elapsed_ms(), 0);
}
