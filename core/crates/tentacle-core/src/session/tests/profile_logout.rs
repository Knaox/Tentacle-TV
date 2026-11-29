//! « Se déconnecter » depuis la séance d'un PROFIL (D-27, décision de Damien du 23/11) : le
//! profil ET le compte de l'appareil disent au revoir au serveur, et la séance de profil s'oublie.

use super::*;

#[test]
fn logging_out_of_a_profile_session_signs_the_device_account_out_too() {
    let host = TestHost::new();
    host.platform.set_device(DeviceInfo {
        platform: Platform::Desktop,
        device_name: "Desktop".to_owned(),
        client_name: "Tentacle TV - Desktop".to_owned(),
        app_version: "1.50.0".to_owned(),
    });
    host.http.replay("tentacle/auth_login.ok.json");
    host.http
        .replay_under("/api/jellyfin", "jellyfin/authenticate_by_name.ok.json");
    host.http.replay("tentacle/auth_logout.ok.json");
    let login = json!({ "domain": "session", "type": "loginServer", "serverUrl": "https://tentacle.test",
        "username": "Knaoxtest", "password": "mot-de-passe" });
    assert_eq!(host.ask(login)["status"], "ok");
    // La session ouverte est celle d'un PROFIL : le compte attend dans la réserve.
    host.platform.set_item(
        "tentacle_profile_session",
        r##"{"id":"11111111111111111111111111111111","name":"Invité","kind":"guest","color":"violet"}"##,
    );
    host.platform.set_item(
        "tentacle_account_session",
        r#"{"token":"jeton-du-compte","user":"{\"Id\":\"22222222222222222222222222222222\"}","deviceId":null}"#,
    );
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "logout" }))["status"],
        "ok"
    );
    let bearers: Vec<String> = host
        .http
        .requests()
        .into_iter()
        .filter(|request| request.url.ends_with("/api/auth/logout"))
        .filter_map(|request| request.header_value("Authorization").map(str::to_owned))
        .collect();
    assert_eq!(
        bearers,
        vec!["Bearer jeton-factice-de-test", "Bearer jeton-du-compte"],
        "le profil, puis le compte"
    );
    for key in ["tentacle_token", "tentacle_profile_session", "tentacle_account_session"] {
        assert_eq!(host.platform.item(key), None, "{key} effacée");
    }
    assert!(host.context().session.current().is_none());
}
