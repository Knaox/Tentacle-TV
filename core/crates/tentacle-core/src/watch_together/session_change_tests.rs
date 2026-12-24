//! La panne du 24/12, rejouée : l'app est connectée à un serveur Tentacle, passe à Jellyfin en direct SANS être
//! relancée, et entre dans un groupe. Puis le changement de compte en pleine séance.

use serde_json::{Value, json};

use super::direct::tests::{Bench, ITEM};
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_URL, TestHost};

/// La session enregistrée devient celle-ci (`install`, comme après « Changer de serveur » et une connexion).
fn signs_in_direct(bench: &Bench, account: &str, name: &str, token: &str) {
    let user = json!({ "Id": account, "Name": name, "Policy": { "IsAdministrator": false } });
    let direct = json!({ "baseUrl": TEST_JELLYFIN_URL, "serverId": "s", "deviceId": format!("graine-{account}") });
    bench.host.platform.set_item("tentacle_token", token);
    bench.host.platform.set_item("tentacle_user", &user.to_string());
    bench
        .host
        .platform
        .set_item("tentacle_direct_session", &direct.to_string());
    let restored = bench.host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["userId"], account, "{restored}");
    bench.host.settle();
}

/// Une session par le serveur Tentacle (`account` : un compte, ou un profil de la Famille).
fn signs_in_to_the_server(bench: &Bench, account: &str, token: &str) {
    let user = json!({ "Id": account, "Name": account, "Policy": { "IsAdministrator": false } });
    let platform = &bench.host.platform;
    platform.remove_item("tentacle_direct_session");
    platform.set_item("tentacle_server_url", TEST_SERVER_URL);
    platform.set_item("tentacle_token", token);
    platform.set_item("tentacle_user", &user.to_string());
    let restored = bench.host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["userId"], account, "{restored}");
    bench.host.settle();
}

/// Les sockets encore ouvertes : leur adresse, et ce que l'app y a dit.
fn open_lines(bench: &Bench) -> Vec<(String, String)> {
    let opened = bench.host.sockets.opened();
    let open = opened.iter().filter(|socket| socket.closed().is_none());
    open.map(|socket| (socket.request.url.clone(), socket.sent_texts().join(" ")))
        .collect()
}

fn joined(bench: &Bench, name: &str) {
    let reply = bench.ask("syncplayCreate", json!({ "groupName": "Salon" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    bench.update(
        "GroupJoined",
        json!({ "GroupId": "g1", "GroupName": "Salon", "State": "Idle",
        "Participants": [name, "Knaoxtest2"], "LastUpdatedAt": "2026-11-13T00:51:25.206Z" }),
    );
}

fn opens(bench: &Bench, item: &str) -> Value {
    bench.ask("engineMount", json!({ "device": "appareil-a" }));
    bench.ask("playerMounted", json!({ "mounted": true }));
    let props = json!({ "room": null, "isInGroup": false, "selfId": null, "itemId": item, "claimStartSeconds": 0.0 });
    let seat = bench.ask("engineRender", json!({ "props": props }));
    bench.host.settle();
    seat["data"].clone()
}

#[test]
fn from_a_tentacle_server_to_direct_the_player_follows_the_jellyfin_group() {
    let bench = Bench::new(TestHost::with_server_session());
    bench.ask("sessionOpen", json!({}));
    bench.host.settle();
    signs_in_direct(&bench, "compte-b", "Knaoxtest", "jeton-b");
    joined(&bench, "Knaoxtest");
    // Lancer un film est DIT au groupe : c'est ce qui ne partait pas.
    let seat = opens(&bench, ITEM);
    assert_eq!(seat["active"], true, "{seat}");
    assert!(
        bench.paths().contains(&"/SyncPlay/SetNewQueue".to_owned()),
        "{:?}",
        bench.paths()
    );
}

#[test]
fn from_direct_to_a_tentacle_server_nothing_of_the_jellyfin_group_remains() {
    let bench = Bench::new(TestHost::with_direct_session());
    bench.ask("sessionOpen", json!({}));
    joined(&bench, "Knaoxtest");
    signs_in_to_the_server(&bench, "compte-b", "jeton-b");
    // Une seule ligne ouverte : le canal du serveur, au nouveau nom.
    let lines = open_lines(&bench);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].0.ends_with("/api/ws") && lines[0].1.contains("jeton-b"));
    let view = bench.ask("sessionView", json!({}));
    assert_eq!(view["data"]["transport"], "tentacle", "{view}");
    assert_eq!(view["data"]["isInGroup"], false);
    // Un film ouvert seul ne parle plus au groupe quitté.
    let before = bench.paths().len();
    assert_eq!(opens(&bench, ITEM)["active"], false);
    assert_eq!(bench.paths().len(), before);
}

#[test]
fn a_family_profile_takes_the_server_line_under_its_own_name() {
    let bench = Bench::new(TestHost::with_server_session());
    bench.ask("sessionOpen", json!({}));
    bench.host.settle();
    let before = open_lines(&bench);
    assert_eq!(before.len(), 1, "{before:?}");
    signs_in_to_the_server(&bench, "profil-lea", "jeton-lea");
    let after = open_lines(&bench);
    assert_eq!(after.len(), 1, "{after:?}");
    assert!(
        after[0].1.contains("jeton-lea"),
        "le canal parle encore au nom du compte"
    );
    let view = bench.ask("sessionView", json!({}));
    assert_eq!(view["data"]["selfId"], "profil-lea", "{view}");
}

#[test]
fn another_account_leaves_the_group_of_the_former_and_keeps_nothing_of_it() {
    let bench = Bench::new(TestHost::with_direct_session());
    bench.ask("sessionOpen", json!({}));
    bench.host.ask(json!({ "domain": "library", "type": "liveStart" }));
    bench.host.settle();
    joined(&bench, "Knaoxtest");
    let former: Vec<_> = bench.host.sockets.opened();
    signs_in_direct(&bench, "compte-b", "Bob", "jeton-b");
    assert!(former.iter().all(|socket| socket.closed().is_some()));
    assert_eq!(bench.ask("syncplayRoom", json!({}))["data"], Value::Null);
    let view = bench.ask("sessionView", json!({}));
    assert_eq!(view["data"]["isInGroup"], false, "{view}");
    // La veille du nouveau compte prend la place de l'ancienne, à son nom.
    let last = bench.host.sockets.last().unwrap_or_else(|| panic!("aucune socket"));
    assert!(last.closed().is_none());
    assert!(
        last.request
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value.contains("jeton-b"))
    );
}

#[test]
fn the_same_session_installed_again_disturbs_nothing() {
    let bench = Bench::new(TestHost::with_direct_session());
    signs_in_direct(&bench, "compte-b", "Bob", "jeton-b");
    joined(&bench, "Bob");
    let sockets = bench.host.sockets.opened().len();
    signs_in_direct(&bench, "compte-b", "Bob", "jeton-b");
    assert_eq!(bench.host.sockets.opened().len(), sockets);
    assert_eq!(bench.ask("syncplayRoom", json!({}))["data"]["groupId"], "g1");
}
