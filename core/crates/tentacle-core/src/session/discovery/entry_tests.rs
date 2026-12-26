//! H-13 par la porte : après une session TENTACLE, la déconnexion rouvre la connexion de CE
//! serveur — jamais le Quick Connect du dernier Jellyfin direct de l'appareil.

use serde_json::json;

use crate::host::testing::{TEST_SERVER_URL, TEST_TOKEN, TEST_USER_ID, TestHost};

fn entry_start(host: &TestHost) -> serde_json::Value {
    let entry = host.ask(json!({ "domain": "connect", "type": "entry" }));
    assert_eq!(entry["status"], "ok", "{entry}");
    entry["data"]["start"].clone()
}

#[test]
fn signing_out_of_tentacle_leads_back_to_that_server_not_to_the_last_direct_jellyfin() {
    // Un compte DIRECT gardé sur l'appareil, déconnecté : il serait à « reconnecter ».
    let host = TestHost::with_direct_session();
    assert_eq!(
        host.ask(json!({ "domain": "accounts", "type": "directRemember" }))["status"],
        "ok"
    );
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "logout" }))["status"],
        "ok"
    );
    assert_eq!(
        host.platform.item("tentacle_last_session_mode").as_deref(),
        Some("direct")
    );
    assert_eq!(
        entry_start(&host)["kind"],
        "direct",
        "après une session directe : son Jellyfin"
    );

    // Puis une session PAR LE SERVEUR TENTACLE, refermée.
    host.platform.set_item("tentacle_server_url", TEST_SERVER_URL);
    host.platform.set_item("tentacle_token", TEST_TOKEN);
    host.platform.set_item(
        "tentacle_user",
        &json!({ "Id": TEST_USER_ID, "Name": "Knaoxtest" }).to_string(),
    );
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["mode"], "server", "{restored}");
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "logout" }))["status"],
        "ok"
    );
    assert_eq!(
        host.platform.item("tentacle_last_session_mode").as_deref(),
        Some("server")
    );
    assert_eq!(
        entry_start(&host),
        json!({ "kind": "server", "serverUrl": TEST_SERVER_URL })
    );
}

#[test]
fn a_chosen_tentacle_server_wins_over_the_last_direct_jellyfin_before_any_login() {
    let host = TestHost::with_direct_session();
    for intent in [
        json!({ "domain": "accounts", "type": "directRemember" }),
        json!({ "domain": "session", "type": "changeServer" }),
        json!({ "domain": "session", "type": "setServer", "serverUrl": TEST_SERVER_URL }),
    ] {
        assert_eq!(host.ask(intent.clone())["status"], "ok", "{intent}");
    }
    assert_eq!(
        entry_start(&host),
        json!({ "kind": "server", "serverUrl": TEST_SERVER_URL }),
        "app fermée avant de se connecter : le serveur choisi, pas le Jellyfin d'avant"
    );
}
