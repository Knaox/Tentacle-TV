//! La forme des documents de préférences : la même réponse dans les deux
//! modes (la règle de « Vous regardez encore ? » est éprouvée chez la lecture).

use serde_json::json;

use super::prefs_tests::jellyfin_with_drawer;
use crate::family::testing::assert_parity;
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

#[test]
fn a_document_reads_the_same_with_or_without_a_server() {
    // En direct : jamais écrit, les défauts de la route ; puis ce qu'on y écrit, borné comme elle.
    let direct = TestHost::with_direct_session();
    jellyfin_with_drawer(&direct);
    let read = json!({ "domain": "accounts", "type": "prefRead", "document": "still-watching" });
    assert_parity(
        &direct.ask(read.clone())["data"]["value"],
        &json!({ "stored": false, "settings": { "enabled": true, "afterMs": 5_400_000, "countdownMs": 10_000 } }),
        "jamais écrit",
    );
    let body = json!({ "enabled": false, "afterMs": 60_000, "countdownMs": 30_000 });
    let written =
        direct.ask(json!({ "domain": "accounts", "type": "prefWrite", "document": "still-watching", "value": body }));
    let kept = json!({ "stored": true, "settings": { "enabled": false, "afterMs": 900_000, "countdownMs": 30_000 } });
    assert_parity(&written["data"]["value"], &kept, "écrit");
    assert_parity(&direct.ask(read.clone())["data"]["value"], &kept, "relu");
    // Un corps que la route refuserait est refusé ici, sans rien écrire.
    let invalid = direct.ask(json!({ "domain": "accounts", "type": "prefWrite", "document": "still-watching", "value": { "enabled": true, "afterMs": 1.5, "countdownMs": 10_000 } }));
    assert_eq!(invalid, json!({ "status": "refused", "code": "accounts_pref_invalid" }));
    assert_parity(&direct.ask(read.clone())["data"]["value"], &kept, "après un refus");

    // Avec un serveur : sa réponse, telle quelle.
    let server = TestHost::with_server_session();
    server.http.json(
        HttpMethod::Get,
        "/api/preferences/still-watching",
        200,
        &kept.to_string(),
    );
    assert_eq!(server.ask(read)["data"]["value"], kept);
}

#[test]
fn the_interface_language_follows_the_account() {
    let host = TestHost::with_direct_session();
    jellyfin_with_drawer(&host);
    let read = json!({ "domain": "accounts", "type": "prefRead", "document": "language" });
    assert_eq!(host.ask(read.clone())["data"]["value"], json!({ "language": null }));
    let written = host.ask(
        json!({ "domain": "accounts", "type": "prefWrite", "document": "language", "value": { "language": "fr" } }),
    );
    assert_eq!(written["data"]["value"], json!({ "language": "fr" }));
    assert_eq!(host.ask(read)["data"]["value"], json!({ "language": "fr" }));
    for value in [json!({ "language": "français" }), json!({ "language": 3 }), json!("fr")] {
        let refused =
            host.ask(json!({ "domain": "accounts", "type": "prefWrite", "document": "language", "value": value }));
        assert_eq!(refused["code"], "accounts_pref_invalid");
    }
}
