//! S-02 (audit de sécurité du 14/11) : au REDÉMARRAGE, la session du dernier
//! compte est relue du stockage avant « Qui regarde ? ». Elle n'a rien prouvé :
//! le rechoisir exige son code PIN — la dispense « déjà ouvert » ne vaut que
//! pour un compte ouvert par CE processus.

use serde_json::{Value, json};

use super::door_tests::{LEA, VAULT_LEA, VAULT_TEST, account, ask, two_accounts};
use super::model::DEVICE_ACCOUNTS_KEY;
use crate::host::testing::TestHost;

/// Un cœur NEUF sur le stockage et le coffre d'un appareil : l'app relancée.
fn restarted(device: &TestHost) -> TestHost {
    let next = TestHost::new();
    for key in device.platform.item_keys() {
        if let Some(value) = device.platform.item(&key) {
            next.platform.set_item(&key, &value);
        }
    }
    for key in [VAULT_TEST, VAULT_LEA] {
        if let Some(secret) = device.platform.secret(key) {
            next.platform.set_secret(key, &secret);
        }
    }
    let restored = next.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(
        restored["data"]["userId"], LEA,
        "la session de Léa est relue : {restored}"
    );
    next
}

fn open(host: &TestHost, pin: Option<&str>) -> Value {
    ask(
        host,
        json!({ "type": "directOpen", "account": account(LEA), "pin": pin }),
    )["data"]
        .clone()
}

#[test]
fn a_restored_session_does_not_spare_its_pin() {
    // Deux comptes sur l'appareil ; Léa, ouverte, pose son code.
    let device = two_accounts();
    let set = ask(
        &device,
        json!({ "type": "directSetPin", "account": account(LEA), "next": "4071" }),
    );
    assert_eq!(set["data"]["refusal"], json!(null), "{set}");
    // Dans le MÊME processus, rechoisir Léa referme l'écran sans code : on y est.
    assert_eq!(open(&device, None)["refusal"], json!(null));

    // L'app relancée : « Qui regarde ? » se pose, et Léa demande SON code.
    let relaunched = restarted(&device);
    let state = ask(&relaunched, json!({ "type": "directState" }));
    assert_eq!(state["data"]["launch"], json!({ "kind": "picker" }), "{state}");
    assert_eq!(open(&relaunched, None)["refusal"], json!({ "kind": "pinRequired" }));
    let wrong = open(&relaunched, Some("0000"));
    assert_eq!(wrong["refusal"]["kind"], "pinInvalid", "{wrong}");
    // Le bon code l'ouvre ; ensuite, dans ce processus, plus de code.
    assert_eq!(open(&relaunched, Some("4071"))["refusal"], json!(null));
    assert_eq!(open(&relaunched, None)["refusal"], json!(null));
}

/// « Qui regarde ? » au lancement, tel que l'app le vit : ni sans code, ni avec un code faux.
#[test]
fn who_is_watching_after_a_relaunch_wants_the_code() {
    let device = two_accounts();
    ask(
        &device,
        json!({ "type": "directSetPin", "account": account(LEA), "next": "4071" }),
    );
    let relaunched = restarted(&device);
    let family = |intent: Value| {
        let mut intent = intent;
        intent["domain"] = json!("family");
        relaunched.ask(intent)["data"].clone()
    };
    let signed_in = || relaunched.ask(json!({ "domain": "session", "type": "current" }))["data"]["userId"].clone();
    let asked = family(json!({ "type": "whoOpening", "wait": true }));
    assert_eq!((&asked["asks"], &asked["leftSession"]), (&json!(true), &json!(true)));
    let tiles = asked["board"]["tiles"].as_array().expect("des profils").clone();
    let lea = tiles.iter().find(|tile| tile["userId"] == LEA).expect("Léa");
    assert_eq!(lea["needsPin"], true);

    for pin in [Value::Null, json!("0000")] {
        let refused = family(json!({ "type": "whoPick", "id": lea["id"], "pin": pin }));
        assert_eq!(
            (&refused["kind"], signed_in()),
            (&json!("pin"), Value::Null),
            "{refused}"
        );
    }
    let opened = family(json!({ "type": "whoPick", "id": lea["id"], "pin": "4071" }));
    assert_eq!((&opened["kind"], signed_in()), (&json!("opened"), json!(LEA)));
}

/// L'app tuée pendant que sa session se refermait : la mémoire de l'appareil ne la tient plus, le stockage si.
/// Elle se répare au lancement — sans dispenser du code.
#[test]
fn a_repaired_session_does_not_spare_its_pin_either() {
    let device = two_accounts();
    ask(
        &device,
        json!({ "type": "directSetPin", "account": account(LEA), "next": "4071" }),
    );
    let mut memory: Value =
        serde_json::from_str(&device.platform.item(DEVICE_ACCOUNTS_KEY).expect("le document")).expect("du JSON");
    memory["active"] = Value::Null;
    device.platform.set_item(DEVICE_ACCOUNTS_KEY, &memory.to_string());

    let relaunched = restarted(&device);
    assert_eq!(open(&relaunched, None)["refusal"], json!({ "kind": "pinRequired" }));
    assert_eq!(open(&relaunched, Some("0000"))["refusal"]["kind"], "pinInvalid");
    assert_eq!(open(&relaunched, Some("4071"))["refusal"], json!(null));
}

#[test]
fn leaving_the_profile_ends_the_dispensation() {
    let device = two_accounts();
    ask(
        &device,
        json!({ "type": "directSetPin", "account": account(LEA), "next": "4071" }),
    );
    // « Changer de profil » : la session se referme, le code est exigé de nouveau.
    ask(&device, json!({ "type": "directLeave" }));
    assert_eq!(open(&device, None)["refusal"], json!({ "kind": "pinRequired" }));
}
