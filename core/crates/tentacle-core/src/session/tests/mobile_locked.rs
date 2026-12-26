//! Un secret qui ne se lit pas (téléphone verrouillé) n'est pas un secret absent.

use super::mobile::{GUEST_ID, ask, in_guest_profile, session};
use super::*;

/// Le jeton refusé écran verrouillé : ce qui ne se lit pas n'est pas « absent ». Ni déconnexion, ni
/// identifiants effacés, ni compte ouvert à la place d'un profil ; déverrouillé, tout se tranche.
#[test]
fn a_locked_phone_never_signs_out() {
    let host = TestHost::with_server_session();
    host.platform.set_item(
        "tentacle_credentials",
        r#"{"username":"Knaoxtest","password":"mot-de-passe"}"#,
    );
    host.platform.lock_items(&["tentacle_credentials"]);
    let active = |active: bool| {
        ask(
            &host,
            json!({ "domain": "session", "type": "appActive", "active": active }),
        );
    };
    active(false);
    host.http.replay("tentacle/auth_refresh.invalid.json");
    assert_eq!(ask(&host, session("validate"))["data"], "unreachable");
    assert!(host.context().session.current().is_some());
    assert!(host.platform.item("tentacle_credentials").is_some());

    host.platform.lock_items(&[]);
    active(true);
    host.http.replay("tentacle/auth_refresh.invalid.json");
    host.http.replay("tentacle/auth_login.ok.json");
    assert_eq!(ask(&host, session("validate"))["data"], "ok");

    let host = in_guest_profile();
    host.platform.lock_items(&["tentacle_profile_session"]);
    host.http.replay("tentacle/auth_refresh.invalid.json");
    assert_eq!(ask(&host, session("validate"))["data"], "unreachable");
    assert_eq!(host.context().session.user_id().as_deref(), Some(GUEST_ID));
}

/// App ouverte, des identifiants illisibles le resteront : la session finit, l'écran de connexion s'ouvre.
#[test]
fn unreadable_credentials_in_the_foreground_end_the_session() {
    let host = TestHost::with_server_session();
    host.platform.set_item("tentacle_credentials", "{}");
    host.platform.lock_items(&["tentacle_credentials"]);
    host.http.replay("tentacle/auth_refresh.invalid.json");
    assert_eq!(ask(&host, session("validate"))["data"], "expired");
    assert!(host.context().session.current().is_none());
}
