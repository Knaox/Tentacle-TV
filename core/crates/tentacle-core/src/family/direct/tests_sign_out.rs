//! F-24 — se déconnecter de l'appareil (d'un compte, puis de tous) ne casse JAMAIS la famille :
//! après reconnexion elle s'affiche, se gère et se dissout ; un lien périmé se répare seul.

use serde_json::{Value, json};

use super::tests::{LEA, account, ask, device, family, open, refused, sign_in};
use crate::accounts::direct::AccountRef;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_ID, TEST_USER_ID};

fn logout(host: &crate::host::testing::TestHost) {
    let done = ask(host, json!({ "domain": "session", "type": "logout" }));
    assert_eq!(done["status"], "ok", "{done}");
}

/// Une connexion que NUL écran ne « retient » : Quick Connect quitte l'écran dès que la session
/// s'ouvre, `accounts/directRemember` ne part jamais. La session retient elle-même le compte.
fn sign_in_untold(host: &crate::host::testing::TestHost, name: &str, password: &str) {
    let login = ask(
        host,
        json!({ "domain": "session", "type": "loginDirect", "baseUrl": TEST_JELLYFIN_URL, "username": name, "password": password }),
    );
    assert_eq!(login["status"], "ok", "{login}");
}

/// Léa (propriétaire) et Knaoxtest (membre), tous deux connectés sur l'appareil.
fn family_of_two() -> (crate::host::testing::TestHost, super::fake_jellyfin::FakeJellyfin) {
    let (host, jellyfin) = device();
    sign_in(&host, "Léa", "mdp-lea");
    family(&host, json!({ "type": "directFamilyFound" }));
    open(&host, TEST_USER_ID);
    family(&host, json!({ "type": "directFamilyJoin", "owner": account(LEA) }));
    (host, jellyfin)
}

#[test]
fn signing_everyone_out_then_back_in_keeps_the_family_manageable() {
    let (host, jellyfin) = family_of_two();
    // Les DEUX comptes se déconnectent de l'appareil.
    logout(&host);
    open(&host, LEA);
    logout(&host);
    let state = ask(&host, json!({ "domain": "accounts", "type": "directState" }));
    assert_eq!(
        state["data"]["launch"],
        json!({ "kind": "signIn" }),
        "plus aucun compte connecté : la connexion"
    );
    // La déconnexion ne dissout rien : la famille et le lien sont toujours chez Jellyfin.
    assert_eq!(
        jellyfin.pref(LEA, "family").unwrap()["members"][0]["userId"],
        TEST_USER_ID
    );
    assert_eq!(jellyfin.pref(TEST_USER_ID, "family-link").unwrap()["ownerId"], LEA);

    // La propriétaire se reconnecte, sans qu'un écran le dise à l'appareil.
    sign_in_untold(&host, "Léa", "mdp-lea");
    let view = family(&host, json!({ "type": "directFamily" }));
    assert_eq!((&view["role"], &view["source"]), (&json!("owner"), &json!("live")));
    assert_eq!(view["writable"], true);
    assert_eq!(view["profiles"].as_array().map(Vec::len), Some(2));
    // Le membre, toujours déconnecté d'ici, y figure — à reconnecter.
    assert_eq!(view["profiles"][1]["onDevice"], false);
    // Elle se gère…
    let set = family(
        &host,
        json!({ "type": "directFamilySetMember", "userId": TEST_USER_ID, "parent": true }),
    );
    assert_eq!(set["profiles"][1]["parent"], true);
    // … et se dissout.
    let gone = family(&host, json!({ "type": "directFamilyDissolve" }));
    assert_eq!((&gone["role"], &gone["canFound"]), (&Value::Null, &json!(true)));
    assert_eq!(jellyfin.pref(LEA, "family"), None);
}

#[test]
fn a_member_signed_back_in_alone_still_sees_the_family() {
    let (host, _jellyfin) = family_of_two();
    logout(&host);
    open(&host, LEA);
    logout(&host);
    // Le membre revient seul : Jellyfin lui refuse les préférences de Léa, la copie de son lien parle.
    sign_in_untold(&host, "Knaoxtest", "mdp-knaox");
    let view = family(&host, json!({ "type": "directFamily" }));
    assert_eq!((&view["role"], &view["source"]), (&json!("member"), &json!("snapshot")));
    assert_eq!((&view["writable"], &view["canFound"]), (&json!(false), &json!(false)));
}

#[test]
fn a_link_to_a_family_dissolved_meanwhile_clears_itself() {
    let (host, jellyfin) = family_of_two();
    // Knaoxtest se déconnecte ; Léa dissout pendant son absence : le lien de Knaoxtest reste chez lui.
    logout(&host);
    open(&host, LEA);
    family(&host, json!({ "type": "directFamilyDissolve" }));
    assert!(jellyfin.pref(TEST_USER_ID, "family-link").is_some(), "le lien périmé");
    // Knaoxtest revient : la famille, lue à l'instant par Léa (sur l'appareil), n'existe plus.
    sign_in_untold(&host, "Knaoxtest", "mdp-knaox");
    let view = family(&host, json!({ "type": "directFamily" }));
    assert_eq!((&view["role"], &view["canFound"]), (&Value::Null, &json!(true)));
    assert_eq!(
        jellyfin.pref(TEST_USER_ID, "family-link"),
        None,
        "le lien s'est effacé seul"
    );
    // Il n'est plus prisonnier d'une famille qu'il ne voit pas : il peut en fonder une.
    assert_eq!(family(&host, json!({ "type": "directFamilyFound" }))["role"], "owner");
}

#[test]
fn a_session_the_device_holds_as_signed_out_repairs_itself_at_start() {
    let (host, _jellyfin) = family_of_two();
    open(&host, LEA);
    // L'état cassé d'avant (une reconnexion que l'appareil n'a pas retenue) : la session de Léa
    // est ouverte, mais l'appareil la dit déconnectée et n'a plus son secret.
    let context = host.context();
    let lea = AccountRef {
        server_id: TEST_SERVER_ID.to_owned(),
        user_id: LEA.to_owned(),
    };
    host.block_on(crate::accounts::direct::account_signed_out(&context, &lea))
        .expect("l'état cassé");
    assert_eq!(refused(&host, json!({ "type": "directFamily" })), "no_session");
    // Au démarrage, la session reprise remet son compte dans la mémoire de l'appareil.
    let restored = ask(&host, json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["status"], "ok", "{restored}");
    let view = family(&host, json!({ "type": "directFamily" }));
    assert_eq!((&view["role"], &view["writable"]), (&json!("owner"), &json!(true)));
    assert_eq!(view["profiles"].as_array().map(Vec::len), Some(2));
}
