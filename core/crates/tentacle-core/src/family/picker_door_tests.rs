//! Essais de `picker_door` : la bascule d'une session après le choix d'un profil.
use serde_json::json;

use super::picker_door::*;
use super::profile_session::{ACCOUNT_SESSION_KEY, PROFILE_SESSION_KEY, SessionKeys, TOKEN_KEY};

fn personal_keys() -> SessionKeys {
    SessionKeys {
        token: Some("jeton-compte".into()),
        user: Some(r#"{"Id":"compte","Name":"Compte"}"#.into()),
        ..SessionKeys::default()
    }
}

#[test]
fn son_propre_profil_depuis_le_compte_ne_bascule_pas() {
    let picked = json!({ "personal": true, "profile": { "userId": "compte", "name": "Compte" } });
    assert!(switch_writes(&personal_keys(), &picked).expect("lu").is_none());
}

#[test]
fn le_profil_d_un_autre_met_le_compte_de_cote() {
    let picked = json!({ "personal": false, "token": "jeton-profil", "user": { "id": "enfant", "name": "Léa" },
        "profile": { "userId": "enfant", "name": "Léa", "kind": "guest", "color": "violet", "hasPin": false } });
    let writes = switch_writes(&personal_keys(), &picked).expect("lu").expect("bascule");
    let token = writes
        .iter()
        .find(|write| write.key == TOKEN_KEY)
        .and_then(|write| write.value.clone());
    assert_eq!(token.as_deref(), Some("jeton-profil"));
    assert!(
        writes
            .iter()
            .any(|write| write.key == ACCOUNT_SESSION_KEY && write.value.is_some())
    );
    assert!(
        writes
            .iter()
            .any(|write| write.key == PROFILE_SESSION_KEY && write.value.is_some())
    );
}
