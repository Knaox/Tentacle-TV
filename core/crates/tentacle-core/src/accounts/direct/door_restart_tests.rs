//! S-02 (audit de sécurité du 14/11) : au REDÉMARRAGE, la session du dernier
//! compte est relue du stockage avant « Qui regarde ? ». Elle n'a rien prouvé :
//! le rechoisir exige son code PIN — la dispense « déjà ouvert » ne vaut que
//! pour un compte ouvert par CE processus.

use serde_json::{Value, json};

use super::door_tests::{LEA, VAULT_LEA, VAULT_TEST, account, ask, two_accounts};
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
