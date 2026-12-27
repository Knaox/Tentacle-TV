//! Les invités sans serveur : des comptes Jellyfin cachés, créés par un administrateur.

use serde_json::{Value, json};

use super::tests::{LEA, account, device, family, open, refused, sign_in};
use crate::host::testing::{TEST_SERVER_ID, TEST_USER_ID, TestHost};

/// Léa (administratrice) fonde sa famille sur l'appareil.
fn lea_owner() -> (TestHost, super::fake_jellyfin::FakeJellyfin) {
    let (host, jellyfin) = device();
    sign_in(&host, "Léa", "mdp-lea");
    family(&host, json!({ "type": "directFamilyFound" }));
    (host, jellyfin)
}

fn guest_id(view: &Value) -> String {
    view["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tile| tile["kind"] == "guest")
        .and_then(|tile| tile["userId"].as_str())
        .expect("un invité")
        .to_owned()
}

#[test]
fn an_administrator_creates_a_hidden_guest_opened_on_this_device() {
    let (host, jellyfin) = lea_owner();
    let view = family(
        &host,
        json!({ "type": "directFamilyCreateGuest", "name": "Zoé", "lang": "fr" }),
    );
    let guest = guest_id(&view);
    let tile = &view["profiles"][1];
    assert_eq!(
        (&tile["name"], &tile["onDevice"], &tile["manageable"]),
        (&json!("Zoé"), &json!(true), &json!(true))
    );
    // Le compte chez Jellyfin : caché, jamais administrateur, sans téléchargement, les bibliothèques de Léa.
    let account_jf = jellyfin.user(&guest).expect("le compte de l'invité");
    assert_eq!(account_jf.name, "Zoe - invite de Lea");
    assert_eq!(account_jf.policy["IsHidden"], true);
    assert_eq!(account_jf.policy["IsAdministrator"], false);
    assert_eq!(account_jf.policy["EnableContentDownloading"], false);
    assert_eq!(account_jf.policy["EnabledFolders"], json!(["films"]));
    // Son jeton est au coffre, son mot de passe nulle part.
    let secret = host
        .platform
        .secret(&format!("tentacle_account_token:{TEST_SERVER_ID}:{guest}"))
        .expect("le jeton de l'invité");
    assert!(!secret.contains(&account_jf.password));
    assert!(
        !host
            .platform
            .item("tentacle_device_accounts")
            .unwrap()
            .contains(&account_jf.password)
    );
    // Son lien, écrit avec SON jeton.
    assert_eq!(jellyfin.pref(&guest, "family-link").unwrap()["kind"], "guest");
    // L'invité s'ouvre sur cet appareil comme tout compte.
    open(&host, &guest);
    let current = host.ask(json!({ "domain": "session", "type": "current" }));
    assert_eq!(current["data"]["userId"], guest);
    // Sa page Famille : il voit tout le monde, il ne gère rien, son code est à qui l'a créé.
    let page = host.ask(json!({ "domain": "family", "type": "familyPage" }))["data"].clone();
    assert_eq!(
        (
            &page["ownPin"],
            &page["addGuest"]["shown"],
            page["people"].as_array().map(Vec::len)
        ),
        (&Value::Null, &json!(false), Some(2))
    );
}

#[test]
fn a_guest_is_brought_to_another_device_by_an_administrator() {
    let (host, jellyfin) = lea_owner();
    let guest = guest_id(&family(
        &host,
        json!({ "type": "directFamilyCreateGuest", "name": "Zoé" }),
    ));
    // Un second appareil où Léa se connecte : l'invité y paraît sans jeton…
    let other = TestHost::with_direct_session();
    jellyfin.serve(&other);
    sign_in(&other, "Léa", "mdp-lea");
    let view = family(&other, json!({ "type": "directFamily" }));
    assert_eq!(view["profiles"][1]["onDevice"], false);
    // … et s'y ouvre : Quick Connect autorisé par Léa au nom de l'invité, son jeton au coffre de CET appareil.
    let brought = family(&other, json!({ "type": "directFamilyBringGuest", "userId": guest }));
    assert_eq!(brought["profiles"][1]["onDevice"], true);
    open(&other, &guest);
    // Par Quick Connect autorisé par Léa : aucun mot de passe reposé, le premier appareil garde son jeton.
    let live_tokens = jellyfin
        .0
        .borrow()
        .tokens
        .values()
        .filter(|owner| **owner == guest)
        .count();
    assert_eq!(live_tokens, 2, "un jeton par appareil, aucun révoqué");
}

#[test]
fn removing_a_guest_deletes_its_jellyfin_account() {
    let (host, jellyfin) = lea_owner();
    let guest = guest_id(&family(
        &host,
        json!({ "type": "directFamilyCreateGuest", "name": "Zoé" }),
    ));
    let view = family(&host, json!({ "type": "directFamilyRemoveGuest", "userId": guest }));
    assert_eq!(view["profiles"].as_array().unwrap().len(), 1);
    assert!(jellyfin.0.borrow().deleted.contains(&guest));
    assert!(
        host.platform
            .secret(&format!("tentacle_account_token:{TEST_SERVER_ID}:{guest}"))
            .is_none()
    );
}

#[test]
fn three_guests_at_most() {
    let (host, _jellyfin) = lea_owner();
    for name in ["Zoé", "Noé", "Léo"] {
        family(&host, json!({ "type": "directFamilyCreateGuest", "name": name }));
    }
    let view = family(&host, json!({ "type": "directFamily" }));
    assert_eq!(view["guestsBlock"], "guestsFull");
    assert_eq!(
        refused(&host, json!({ "type": "directFamilyCreateGuest", "name": "Eva" })),
        "family.guests_full"
    );
}

#[test]
fn a_plain_member_cannot_create_guests() {
    let (host, _jellyfin) = lea_owner();
    open(&host, TEST_USER_ID);
    family(&host, json!({ "type": "directFamilyJoin", "owner": account(LEA) }));
    assert_eq!(
        refused(&host, json!({ "type": "directFamilyCreateGuest", "name": "Zoé" })),
        "family.direct_guests_need_admin"
    );
}

#[test]
fn dissolving_takes_the_guests_and_the_links_away() {
    let (host, jellyfin) = lea_owner();
    let guest = guest_id(&family(
        &host,
        json!({ "type": "directFamilyCreateGuest", "name": "Zoé" }),
    ));
    open(&host, TEST_USER_ID);
    family(&host, json!({ "type": "directFamilyJoin", "owner": account(LEA) }));
    open(&host, LEA);
    let view = family(&host, json!({ "type": "directFamilyDissolve" }));
    assert_eq!((&view["role"], &view["canFound"]), (&Value::Null, &json!(true)));
    assert_eq!(jellyfin.pref(LEA, "family"), None);
    assert_eq!(jellyfin.pref(TEST_USER_ID, "family-link"), None);
    assert!(jellyfin.0.borrow().deleted.contains(&guest));
}

#[test]
fn the_owner_sets_a_guest_pin_that_follows_the_guest() {
    let (host, jellyfin) = lea_owner();
    let guest = guest_id(&family(
        &host,
        json!({ "type": "directFamilyCreateGuest", "name": "Zoé" }),
    ));
    let view = family(
        &host,
        json!({ "type": "directFamilySetGuestPin", "userId": guest, "next": "4321" }),
    );
    assert_eq!(view["profiles"][1]["hasPin"], true);
    // L'empreinte vit chez Jellyfin, dans les préférences de l'invité.
    assert!(
        jellyfin
            .pref(&guest, "pin")
            .is_some_and(|pin| pin["verifier"].is_string())
    );
    // L'ouvrir demande son code.
    let opened = host.ask(json!({ "domain": "accounts", "type": "directOpen", "account": account(&guest) }));
    assert_eq!(opened["data"]["refusal"]["kind"], "pinRequired", "{opened}");
    let opened =
        host.ask(json!({ "domain": "accounts", "type": "directOpen", "account": account(&guest), "pin": "4321" }));
    assert_eq!(opened["data"]["refusal"], Value::Null, "{opened}");
}

#[test]
fn the_chosen_color_is_kept_and_the_sheet_says_the_gestures() {
    let (host, _jellyfin) = lea_owner();
    let view = family(
        &host,
        json!({ "type": "directFamilyCreateGuest", "name": "Zoé", "color": "teal" }),
    );
    let tile = &view["profiles"][1];
    assert_eq!(tile["color"], "teal");
    // La fiche de l'invité, pour sa propriétaire : son code, puis le supprimer.
    assert_eq!(
        tile["gestures"],
        json!([{ "kind": "pin", "hasPin": false }, { "kind": "delete" }])
    );
    // Sa propre tuile : rien.
    assert_eq!(view["profiles"][0]["gestures"], json!([]));
    // « Qui regarde ? » montre la même couleur.
    let state = host.ask(json!({ "domain": "accounts", "type": "directState" }));
    let zoe = state["data"]["picker"]["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| profile["name"] == "Zoé")
        .cloned()
        .expect("Zoé dans « Qui regarde ? »");
    assert_eq!(zoe["color"], "teal");
    // Un nom hors du contrat n'est pas gardé.
    let view = family(
        &host,
        json!({ "type": "directFamilyCreateGuest", "name": "Eva", "color": "chartreuse" }),
    );
    let eva = view["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tile| tile["name"] == "Eva")
        .unwrap();
    assert_ne!(eva["color"], "chartreuse");
}
