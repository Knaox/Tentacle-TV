//! S-03 (audit de sécurité du 14/11) : un administrateur de Jellyfin n'agit
//! AU NOM d'un invité que si Jellyfin confirme que c'en est un. Le document de
//! famille peut ranger n'importe quel identifiant parmi les invités (il vient
//! des préférences d'un compte) : jamais un Quick Connect autorisé ni un
//! compte supprimé sur sa seule foi.

use serde_json::{Value, json};

use super::fake_jellyfin::FakeJellyfin;
use super::tests::{LEA, TOM, device, family, refused, sign_in};
use crate::host::testing::TestHost;

/// Léa (administratrice) fonde sa famille et crée Zoé ; puis le document est
/// FALSIFIÉ : la place de l'invitée désigne Tom, un compte ORDINAIRE.
fn forged_family() -> (TestHost, FakeJellyfin) {
    let (host, jellyfin) = device();
    sign_in(&host, "Léa", "mdp-lea");
    family(&host, json!({ "type": "directFamilyFound" }));
    family(&host, json!({ "type": "directFamilyCreateGuest", "name": "Zoé" }));
    {
        let mut state = jellyfin.0.borrow_mut();
        let lea = state.users.iter_mut().find(|user| user.id == LEA).expect("Léa");
        let text = lea.prefs["tentacle.family"].as_str().expect("le document").to_owned();
        let mut document: Value = serde_json::from_str(&text).expect("du JSON");
        document["guests"][0]["userId"] = json!(TOM);
        lea.prefs
            .insert("tentacle.family".to_owned(), json!(document.to_string()));
    }
    (host, jellyfin)
}

/// Aucun code Quick Connect n'a été autorisé, aucun compte supprimé.
fn nothing_done_for(jellyfin: &FakeJellyfin, user_id: &str) {
    let state = jellyfin.0.borrow();
    assert!(
        state
            .quick_connect
            .values()
            .all(|(_, authorized)| authorized.as_deref() != Some(user_id)),
        "aucun Quick Connect autorisé au nom de ce compte"
    );
    assert!(
        !state.deleted.iter().any(|deleted| deleted == user_id),
        "ce compte n'est pas supprimé"
    );
}

#[test]
fn an_ordinary_account_filed_as_a_guest_is_never_opened_by_the_administrator() {
    let (_, jellyfin) = forged_family();
    // Un autre appareil où Léa se connecte : « l'invité » (Tom) n'y a pas de jeton.
    let other = TestHost::with_direct_session();
    jellyfin.serve(&other);
    sign_in(&other, "Léa", "mdp-lea");
    let code = refused(&other, json!({ "type": "directFamilyBringGuest", "userId": TOM }));
    assert_eq!(code, "family.direct_guest_unverified");
    nothing_done_for(&jellyfin, TOM);
    // Par « Qui regarde ? » non plus : la tuile reste fermée.
    let opened = other.ask(json!({ "domain": "accounts", "type": "directOpen",
        "account": { "serverId": crate::host::testing::TEST_SERVER_ID, "userId": TOM } }));
    assert_ne!(opened["data"]["refusal"], Value::Null, "{opened}");
    nothing_done_for(&jellyfin, TOM);
}

#[test]
fn an_ordinary_account_filed_as_a_guest_is_never_deleted() {
    let (host, jellyfin) = forged_family();
    let code = refused(&host, json!({ "type": "directFamilyRemoveGuest", "userId": TOM }));
    assert_eq!(code, "family.direct_guest_unverified");
    nothing_done_for(&jellyfin, TOM);
    // La dissolution emporte la famille, jamais ce compte.
    family(&host, json!({ "type": "directFamilyDissolve" }));
    nothing_done_for(&jellyfin, TOM);
    assert!(jellyfin.user(TOM).is_some());
}
