//! « Qui regarde ? » avec la Famille sans serveur : les absents de l'appareil.

use serde_json::{Value, json};

use super::tests::{LEA, TOM, account, family, open, sign_in};
use crate::host::testing::TestHost;

fn direct(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("accounts");
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

fn tiles(state: &Value) -> Vec<(String, Value, Value)> {
    state["picker"]["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tile| {
            (
                tile["name"].as_str().unwrap().to_owned(),
                tile["familyKind"].clone(),
                tile["signedIn"].clone(),
            )
        })
        .collect()
}

#[test]
fn the_family_shows_on_the_picker_and_absent_people_open_their_own_way() {
    // Le salon : Léa (administratrice) fonde la famille, Tom la rejoint, Zoé est créée.
    let (salon, jellyfin) = super::tests::device();
    sign_in(&salon, "Léa", "mdp-lea");
    family(&salon, json!({ "type": "directFamilyFound" }));
    sign_in(&salon, "Tom", "mdp-tom");
    family(&salon, json!({ "type": "directFamilyJoin", "owner": account(LEA) }));
    open(&salon, LEA);
    let zoe = family(&salon, json!({ "type": "directFamilyCreateGuest", "name": "Zoé" }))["profiles"][2]["userId"]
        .as_str()
        .unwrap()
        .to_owned();

    // La chambre : seule Léa s'y connecte ; elle relit sa famille.
    let chambre = TestHost::with_direct_session();
    jellyfin.serve(&chambre);
    direct(&chambre, json!({ "type": "directRemember" }));
    sign_in(&chambre, "Léa", "mdp-lea");
    family(&chambre, json!({ "type": "directFamily" }));
    direct(&chambre, json!({ "type": "directLeave" }));
    let state = direct(&chambre, json!({ "type": "directState" }));
    // L'ordre de la famille d'abord (Léa, Tom, Zoé), puis le compte hors famille (Knaoxtest).
    assert_eq!(
        tiles(&state),
        vec![
            ("Léa".to_owned(), json!("owner"), json!(true)),
            ("Tom".to_owned(), json!("member"), json!(false)),
            ("Zoé".to_owned(), json!("guest"), json!(false)),
            ("Knaoxtest".to_owned(), Value::Null, json!(true)),
        ]
    );
    assert_eq!(state["launch"], json!({ "kind": "picker" }));

    // Tom n'est pas sur l'appareil : le choisir mène à SA connexion.
    let tom = direct(&chambre, json!({ "type": "directOpen", "account": account(TOM) }));
    assert_eq!(tom["signIn"]["name"], "Tom");
    // Zoé s'ouvre : Léa, administratrice, est connectée ici — son jeton s'y fabrique.
    let opened = direct(&chambre, json!({ "type": "directOpen", "account": account(&zoe) }));
    assert_eq!(opened["refusal"], Value::Null, "{opened}");
    let current = chambre.ask(json!({ "domain": "session", "type": "current" }));
    assert_eq!(current["data"]["userId"], zoe);
}

#[test]
fn without_an_administrator_here_a_guest_stays_closed() {
    let (salon, jellyfin) = super::tests::device();
    sign_in(&salon, "Tom", "mdp-tom");
    family(&salon, json!({ "type": "directFamilyFound" }));
    // Tom n'est pas administrateur : pas d'invités du tout (dit à l'écran).
    assert_eq!(
        family(&salon, json!({ "type": "directFamily" }))["guestsBlock"],
        "notAdministrator"
    );
    drop(jellyfin);
}
