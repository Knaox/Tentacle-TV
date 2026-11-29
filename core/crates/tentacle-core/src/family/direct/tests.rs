//! La Famille sans serveur par la PORTE, contre un Jellyfin de doublure qui
//! tient les règles du vrai (préférences d'un autre : administrateur seulement).

use serde_json::{Value, json};

use super::fake_jellyfin::FakeJellyfin;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_ID, TEST_TOKEN, TEST_USER_ID, TestHost};

pub(super) const LEA: &str = "22222222222222222222222222222222";
pub(super) const TOM: &str = "33333333333333333333333333333333";

pub(super) fn ask(host: &TestHost, intent: Value) -> Value {
    host.ask(intent)
}

pub(super) fn family(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("family");
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "réponse : {reply}");
    reply["data"].clone()
}

pub(super) fn refused(host: &TestHost, intent: Value) -> String {
    let mut intent = intent;
    intent["domain"] = json!("family");
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "refused", "réponse : {reply}");
    reply["code"].as_str().unwrap_or_default().to_owned()
}

pub(super) fn account(user_id: &str) -> Value {
    json!({ "serverId": TEST_SERVER_ID, "userId": user_id })
}

/// Un compte se connecte sur l'appareil (il devient la session) et l'appareil le retient.
pub(super) fn sign_in(host: &TestHost, name: &str, password: &str) {
    let login = ask(
        host,
        json!({ "domain": "session", "type": "loginDirect", "baseUrl": TEST_JELLYFIN_URL, "username": name, "password": password }),
    );
    assert_eq!(login["status"], "ok", "{login}");
    let remembered = ask(host, json!({ "domain": "accounts", "type": "directRemember" }));
    assert_eq!(remembered["status"], "ok", "{remembered}");
}

/// Ouvre un compte déjà retenu par l'appareil.
pub(super) fn open(host: &TestHost, user_id: &str) {
    let opened = ask(
        host,
        json!({ "domain": "accounts", "type": "directOpen", "account": account(user_id) }),
    );
    assert_eq!(opened["data"]["refusal"], Value::Null, "{opened}");
}

/// Un appareil en direct : Knaoxtest (compte ordinaire) ouvert ; Léa (administratrice) et Tom existent chez Jellyfin.
pub(super) fn device() -> (TestHost, FakeJellyfin) {
    let host = TestHost::with_direct_session();
    let jellyfin = FakeJellyfin::default();
    jellyfin.add_user(TEST_USER_ID, "Knaoxtest", false, Some(TEST_TOKEN), "mdp-knaox");
    jellyfin.add_user(LEA, "Léa", true, None, "mdp-lea");
    jellyfin.add_user(TOM, "Tom", false, None, "mdp-tom");
    jellyfin.serve(&host);
    assert_eq!(
        ask(&host, json!({ "domain": "accounts", "type": "directRemember" }))["status"],
        "ok"
    );
    (host, jellyfin)
}

#[test]
fn an_account_without_family_may_found_one() {
    let (host, jellyfin) = device();
    let view = family(&host, json!({ "type": "directFamily" }));
    assert_eq!((&view["role"], &view["canFound"]), (&Value::Null, &json!(true)));
    let founded = family(&host, json!({ "type": "directFamilyFound" }));
    assert_eq!(founded["role"], "owner");
    assert_eq!(founded["writable"], true);
    assert_eq!(founded["source"], "live");
    assert_eq!(founded["profiles"][0]["name"], "Knaoxtest");
    // Un compte ordinaire n'a pas d'invités : Jellyfin réserve la création de comptes à ses administrateurs.
    assert_eq!(founded["guestsBlock"], "notAdministrator");
    // La famille vit dans les préférences du propriétaire, chez Jellyfin.
    let stored = jellyfin.pref(TEST_USER_ID, "family").expect("le document");
    assert_eq!(stored["owner"]["userId"], TEST_USER_ID);
    assert_eq!(stored["serverId"], TEST_SERVER_ID);
    // On ne fonde pas deux familles.
    assert_eq!(
        refused(&host, json!({ "type": "directFamilyFound" })),
        "family.already_in_family"
    );
}

#[test]
fn a_member_joins_by_signing_in_on_the_owners_device() {
    let (host, jellyfin) = device();
    sign_in(&host, "Léa", "mdp-lea");
    assert_eq!(
        family(&host, json!({ "type": "directFamilyFound" }))["guestsBlock"],
        Value::Null
    );
    // Knaoxtest s'est connecté sur cet appareil : il peut rejoindre la famille de Léa.
    open(&host, TEST_USER_ID);
    let offer = family(&host, json!({ "type": "directFamily" }));
    assert_eq!(
        offer["joinable"],
        json!([{ "owner": account(LEA), "ownerName": "Léa" }])
    );
    let joined = family(&host, json!({ "type": "directFamilyJoin", "owner": account(LEA) }));
    assert_eq!(joined["role"], "member");
    assert_eq!(joined["ownerName"], "Léa");
    // Le jeton de Léa est sur l'appareil : la famille s'écrit d'ici.
    assert_eq!(joined["writable"], true);
    let kinds: Vec<&str> = joined["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["owner", "member"]);
    // Les deux documents chez Jellyfin : la famille chez Léa, le lien chez Knaoxtest.
    assert_eq!(
        jellyfin.pref(LEA, "family").unwrap()["members"][0]["userId"],
        TEST_USER_ID
    );
    assert_eq!(jellyfin.pref(TEST_USER_ID, "family-link").unwrap()["ownerId"], LEA);
    // Un membre ne règle rien.
    assert_eq!(
        refused(
            &host,
            json!({ "type": "directFamilyRemoveMember", "userId": TEST_USER_ID })
        ),
        "family.not_owner"
    );
    // Sa propre fiche : rien ; celle que Léa voit : parent, droit de créer des invités, retrait.
    assert_eq!(joined["profiles"][1]["gestures"], json!([]));
    open(&host, LEA);
    let seen = family(&host, json!({ "type": "directFamily" }));
    assert_eq!(
        seen["profiles"][1]["gestures"],
        json!([
            { "kind": "parentRole", "on": false, "blocked": false },
            { "kind": "createGuests", "on": false },
            { "kind": "remove" }
        ])
    );
}

#[test]
fn a_member_alone_reads_the_copy_and_cannot_write() {
    let (host, jellyfin) = device();
    sign_in(&host, "Léa", "mdp-lea");
    family(&host, json!({ "type": "directFamilyFound" }));
    open(&host, TEST_USER_ID);
    family(&host, json!({ "type": "directFamilyJoin", "owner": account(LEA) }));
    // Un AUTRE appareil, où seul Knaoxtest est connecté : Jellyfin lui refuse les préférences de Léa.
    let other = TestHost::with_direct_session();
    jellyfin.serve(&other);
    ask(&other, json!({ "domain": "accounts", "type": "directRemember" }));
    let view = family(&other, json!({ "type": "directFamily" }));
    assert_eq!(view["role"], "member");
    assert_eq!(view["source"], "snapshot");
    assert_eq!(view["writable"], false);
    assert_eq!(view["guestsBlock"], "readOnly");
    // Quitter ne demande que son propre jeton : le lien s'efface.
    family(&other, json!({ "type": "directFamilyLeave" }));
    assert_eq!(jellyfin.pref(TEST_USER_ID, "family-link"), None);
    assert_eq!(family(&other, json!({ "type": "directFamily" }))["role"], Value::Null);
}

#[test]
fn the_owner_removes_a_member_and_sets_rights() {
    let (host, jellyfin) = device();
    sign_in(&host, "Léa", "mdp-lea");
    family(&host, json!({ "type": "directFamilyFound" }));
    open(&host, TEST_USER_ID);
    family(&host, json!({ "type": "directFamilyJoin", "owner": account(LEA) }));
    open(&host, LEA);
    let set = family(
        &host,
        json!({ "type": "directFamilySetMember", "userId": TEST_USER_ID, "parent": true, "rights": { "createGuests": true } }),
    );
    assert_eq!(set["profiles"][1]["parent"], true);
    assert_eq!(set["profiles"][1]["rights"], json!({ "createGuests": true }));
    let removed = family(
        &host,
        json!({ "type": "directFamilyRemoveMember", "userId": TEST_USER_ID }),
    );
    assert_eq!(removed["profiles"].as_array().unwrap().len(), 1);
    // Son lien s'efface aussi : l'appareil tient son jeton.
    assert_eq!(jellyfin.pref(TEST_USER_ID, "family-link"), None);
}

#[test]
fn the_family_does_not_exist_with_a_tentacle_server() {
    let host = TestHost::with_server_session();
    assert_eq!(
        refused(&host, json!({ "type": "directFamily" })),
        "accounts_direct_only"
    );
}

#[test]
fn a_gesture_refreshes_the_copy_of_those_signed_in_here() {
    let (host, jellyfin) = device();
    sign_in(&host, "Léa", "mdp-lea");
    family(&host, json!({ "type": "directFamilyFound" }));
    open(&host, TEST_USER_ID);
    family(&host, json!({ "type": "directFamilyJoin", "owner": account(LEA) }));
    open(&host, LEA);
    family(&host, json!({ "type": "directFamilyCreateGuest", "name": "Zoé" }));
    // La copie du membre suit : l'invité créé après son arrivée y figure.
    let link = jellyfin.pref(TEST_USER_ID, "family-link").expect("le lien du membre");
    assert_eq!(link["snapshot"]["guests"].as_array().map(Vec::len), Some(1));
}
