//! Par la PORTE : la déconnexion qui garde la tuile, les serveurs connus et
//! leur oubli, le compte rafraîchi après une revérification.

use serde_json::{Value, json};

use super::door_tests::{LEA, VAULT_LEA, VAULT_TEST, account, ask, sign_in_lea, two_accounts};
use super::for_session::{account_signed_out, known_servers, remember_current, server_seen};
use super::model::AccountRef;
use super::servers::ServerSeen;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_ID, TEST_USER_ID, TestHost};

fn current_user(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "session", "type": "current" }))["data"]["userId"].clone()
}

fn tile<'a>(state: &'a Value, user_id: &str) -> &'a Value {
    let tiles = state["data"]["picker"]["profiles"].as_array().expect("des tuiles");
    tiles
        .iter()
        .find(|tile| tile["account"]["userId"] == user_id)
        .expect("la tuile")
}

#[test]
fn signing_out_kills_the_token_and_keeps_the_tile() {
    let host = two_accounts();
    assert_eq!(
        ask(
            &host,
            json!({ "type": "directSetPin", "account": account(LEA), "next": "4071" })
        )["status"],
        "ok"
    );
    host.http.json(HttpMethod::Post, "/Sessions/Logout", 204, "");
    let before = host.http.count(HttpMethod::Post, "/Sessions/Logout");

    let out = ask(&host, json!({ "type": "directSignOut", "account": account(LEA) }));
    assert_eq!(out["type"], "directSignOut");
    assert_eq!(
        host.http.count(HttpMethod::Post, "/Sessions/Logout"),
        before + 1,
        "Jellyfin est prévenu"
    );
    assert_eq!(host.platform.secret(VAULT_LEA), None);
    assert!(
        host.platform.secret(VAULT_TEST).is_some(),
        "l'autre compte garde son jeton"
    );
    assert_eq!(current_user(&host), json!(null), "c'était la session en cours");
    let lea = tile(&out, LEA);
    assert_eq!(
        (&lea["signedIn"], &lea["hasPin"], &lea["name"]),
        (&json!(false), &json!(true), &json!("Léa"))
    );

    // La choisir : pas de code demandé, pas de session — l'écran de connexion, prérempli.
    let chosen = ask(&host, json!({ "type": "directOpen", "account": account(LEA) }));
    assert_eq!(chosen["data"]["refusal"], json!(null));
    assert_eq!(
        chosen["data"]["signIn"],
        json!({ "account": account(LEA), "serverUrl": TEST_JELLYFIN_URL, "name": "Léa" })
    );
    assert_eq!(current_user(&host), json!(null));

    // Elle se reconnecte : sa tuile se rallume, son code local est toujours là.
    sign_in_lea(&host);
    let back = ask(&host, json!({ "type": "directRemember" }));
    let lea = tile(&back, LEA);
    assert_eq!(
        (&lea["signedIn"], &lea["hasPin"], &lea["current"]),
        (&json!(true), &json!(true), &json!(true))
    );
    assert_eq!(back["data"]["picker"]["profiles"].as_array().map(Vec::len), Some(2));
    assert!(host.platform.secret(VAULT_LEA).is_some());
}

#[test]
fn the_device_remembers_what_its_servers_said_of_themselves() {
    let host = TestHost::with_direct_session();
    let remembered = ask(
        &host,
        json!({ "type": "directRemember", "serverName": "Salon", "serverVersion": "10.11.2" }),
    );
    let servers = remembered["data"]["servers"].as_array().expect("des serveurs");
    assert_eq!(servers.len(), 1);
    let server = &servers[0];
    assert_eq!(
        (
            &server["serverId"],
            &server["name"],
            &server["version"],
            &server["serverUrl"],
            &server["accounts"]
        ),
        (
            &json!(TEST_SERVER_ID),
            &json!("Salon"),
            &json!("10.11.2"),
            &json!(TEST_JELLYFIN_URL),
            &json!(1)
        )
    );
    // Une connexion suivante qui ne dit rien du serveur ne lui retire pas son nom.
    sign_in_lea(&host);
    let again = ask(&host, json!({ "type": "directRemember" }));
    assert_eq!(again["data"]["servers"][0]["name"], "Salon");
    assert_eq!(again["data"]["servers"][0]["accounts"], 2);
    // Le document ne porte toujours aucun secret.
    let stored = host.platform.item("tentacle_device_accounts").expect("le document");
    assert!(!stored.contains("jeton-de-lea"));
}

#[test]
fn forgetting_a_server_forgets_its_accounts_and_their_tokens() {
    let host = two_accounts();
    host.http.json(HttpMethod::Post, "/Sessions/Logout", 204, "");
    let before = host.http.count(HttpMethod::Post, "/Sessions/Logout");
    let gone = ask(
        &host,
        json!({ "type": "directForgetServer", "serverId": TEST_SERVER_ID }),
    );
    assert_eq!(gone["data"]["servers"], json!([]));
    assert_eq!(gone["data"]["picker"]["profiles"], json!([]));
    assert_eq!(gone["data"]["launch"], json!({ "kind": "signIn" }));
    assert_eq!(
        (host.platform.secret(VAULT_TEST), host.platform.secret(VAULT_LEA)),
        (None, None)
    );
    assert_eq!(
        host.http.count(HttpMethod::Post, "/Sessions/Logout"),
        before + 2,
        "un adieu par jeton"
    );
    assert_eq!(current_user(&host), json!(null));
    // Un serveur inconnu : rien ne bouge, aucune erreur.
    let same = ask(&host, json!({ "type": "directForgetServer", "serverId": "inconnu" }));
    assert_eq!(same["status"], "ok");
}

#[test]
fn forgetting_everything_erases_the_device_first_whatever_jellyfin_answers() {
    // « Déjumeler cet appareil » : le coffre, le document et la session partent, puis un adieu par jeton (S-15).
    let host = two_accounts();
    host.http.json(HttpMethod::Post, "/Sessions/Logout", 503, "");
    let before = host.http.count(HttpMethod::Post, "/Sessions/Logout");
    let gone = ask(&host, json!({ "type": "directForgetAll" }));
    assert_eq!(
        (&gone["status"], &gone["type"]),
        (&json!("ok"), &json!("directForgetAll"))
    );
    assert_eq!(gone["data"]["picker"]["profiles"], json!([]));
    assert_eq!(gone["data"]["launch"], json!({ "kind": "signIn" }));
    // Rien ne reste, et rien n'est réécrit après l'effacement — même si Jellyfin refuse l'adieu.
    assert_eq!(host.platform.item("tentacle_device_accounts"), None);
    assert_eq!(
        (host.platform.secret(VAULT_TEST), host.platform.secret(VAULT_LEA)),
        (None, None)
    );
    assert_eq!(current_user(&host), json!(null));
    // Un adieu par jeton au moins (le client rejoue un refus 503).
    assert!(host.http.count(HttpMethod::Post, "/Sessions/Logout") >= before + 2);
    // Rejoué sur un appareil déjà vide : aucune erreur, toujours rien.
    assert_eq!(ask(&host, json!({ "type": "directForgetAll" }))["status"], "ok");
    assert_eq!(host.platform.item("tentacle_device_accounts"), None);
}

#[test]
fn refreshing_reads_the_current_account_again_at_jellyfin() {
    let host = two_accounts();
    // Jellyfin muet : rien ne change, aucune erreur.
    host.http.json(HttpMethod::Get, "/Users/Me", 503, "");
    let unchanged = ask(&host, json!({ "type": "directRefresh" }));
    assert_eq!(
        (&unchanged["status"], &tile(&unchanged, LEA)["name"]),
        (&json!("ok"), &json!("Léa"))
    );

    // Jellyfin dit maintenant que Léa s'appelle « Léa B. », a changé de photo et n'administre plus.
    let me =
        json!({ "Id": LEA, "Name": "Léa B.", "PrimaryImageTag": "nouvelle", "Policy": { "IsAdministrator": false } });
    host.http.json(HttpMethod::Get, "/Users/Me", 200, &me.to_string());
    let refreshed = ask(&host, json!({ "type": "directRefresh" }));
    let lea = tile(&refreshed, LEA);
    assert_eq!((&lea["name"], &lea["imageTag"]), (&json!("Léa B."), &json!("nouvelle")));
    let secret: Value = serde_json::from_str(&host.platform.secret(VAULT_LEA).expect("le secret")).expect("du JSON");
    assert_eq!(
        (&secret["user"]["Name"], &secret["token"]),
        (&json!("Léa B."), &json!("jeton-de-lea"))
    );
    // L'autre compte n'a pas bougé.
    assert_eq!(tile(&refreshed, TEST_USER_ID)["name"], "Knaoxtest");
}

#[test]
fn a_token_that_died_elsewhere_leaves_a_signed_out_tile() {
    let host = two_accounts();
    host.http.json(HttpMethod::Post, "/Sessions/Logout", 204, "");
    let before = host.http.count(HttpMethod::Post, "/Sessions/Logout");
    let context = host.context();
    let lea = AccountRef {
        server_id: TEST_SERVER_ID.to_owned(),
        user_id: LEA.to_owned(),
    };
    host.block_on(account_signed_out(&context, &lea)).expect("retenu");
    // Jellyfin n'est pas rappelé, et la session n'est pas touchée : c'est la session qui s'en charge.
    assert_eq!(host.http.count(HttpMethod::Post, "/Sessions/Logout"), before);
    assert_eq!(current_user(&host), json!(LEA));
    assert_eq!(host.platform.secret(VAULT_LEA), None);
    let state = ask(&host, json!({ "type": "directState" }));
    assert_eq!(tile(&state, LEA)["signedIn"], false);
    assert_eq!(state["data"]["picker"]["currentKey"], json!(null));
    // Une seconde fois : rien de plus.
    host.block_on(account_signed_out(&context, &lea)).expect("sans effet");
}

#[test]
fn the_session_can_feed_the_memory_itself() {
    let host = TestHost::with_direct_session();
    let context = host.context();
    // Un Jellyfin découvert, avant toute connexion : il est déjà proposé.
    let found = ServerSeen {
        server_id: "decouvert",
        url: "http://192.168.1.20:8096/",
        name: Some("Chambre"),
        version: Some("10.11.2"),
    };
    host.block_on(server_seen(&context, &found)).expect("retenu");
    let known = host.block_on(known_servers(&context)).expect("lus");
    // Le Jellyfin de la session est déjà connu (retenu à son ouverture), le découvert s'y ajoute.
    assert_eq!(known.len(), 2);
    let discovered = known
        .iter()
        .find(|server| server.server_url == "http://192.168.1.20:8096")
        .expect("le découvert");
    assert_eq!(discovered.accounts, 0);

    // La connexion directe en cours, mémorisée par la session elle-même, une minute plus tard.
    host.advance(60_000);
    host.block_on(remember_current(&context, Some("Salon".to_owned()), None))
        .expect("mémorisé");
    let state = ask(&host, json!({ "type": "directState" }));
    assert_eq!(
        state["data"]["launch"],
        json!({ "kind": "resume", "account": account(TEST_USER_ID) })
    );
    assert!(host.platform.secret(VAULT_TEST).is_some());
    let names: Vec<&Value> = state["data"]["servers"]
        .as_array()
        .expect("des serveurs")
        .iter()
        .map(|server| &server["name"])
        .collect();
    assert_eq!(names, vec![&json!("Salon"), &json!("Chambre")]);
}
