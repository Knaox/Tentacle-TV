//! La DÉTECTION du serveur sur le réseau local : d'où vient la réponse, le port annoncé, la vérification.

use serde_json::json;

use crate::host::HttpMethod;
use crate::host::testing::TestHost;

#[test]
fn discovery_keeps_where_the_answer_came_from_and_the_announced_port_then_verifies() {
    let host = TestHost::new();
    host.datagrams.reply(
        "192.168.1.20",
        br#"{"Id":"serveur-1","Name":"Maison","Version":"1.51.0","Port":3000,"Address":"http://172.18.0.3:3000"}"#,
    );
    host.datagrams
        .reply("192.168.1.99", br#"{"Id":"imposteur","Name":"Faux","Port":3000}"#);
    host.datagrams.reply("192.168.1.50", b"pas du json");
    host.http.handle(|request| {
        let config = if request.url == "http://192.168.1.20:3000/api/config" {
            r#"{"version":"1.51.0","brandName":"Tentacle TV","serverId":"serveur-1","capabilities":["account.quickConnect"],"features":{"quickConnect":{"enabled":true}}}"#
        } else if request.url == "http://192.168.1.99:3000/api/config" {
            r#"{"version":"1.51.0","brandName":"Tentacle TV","serverId":"un-autre","capabilities":[]}"#
        } else {
            return None;
        };
        Some(Ok(crate::host::testing::json_response(200, config)))
    });
    let found = host.ask(json!({ "domain": "rapid", "type": "discover" }));
    assert_eq!(
        found["data"],
        json!({ "networkSearched": true, "servers": [{ "serverId": "serveur-1", "name": "Maison", "address": "http://192.168.1.20:3000",
            "version": "1.51.0", "quickConnect": true }] })
    );
    assert_eq!(host.datagrams.sent(), [(7360, b"who is TentacleServer?".to_vec())]);
}

#[test]
fn a_server_from_before_is_found_beside_its_jellyfin_and_says_it_cannot_quick_connect() {
    let host = TestHost::new();
    // Seul un Jellyfin répond (sa réponse n'a ni identifiant de Tentacle ni port).
    host.datagrams.reply(
        "192.168.1.20",
        br#"{"Address":"http://172.18.0.2:8096","Id":"jf","Name":"Jellyfin"}"#,
    );
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.50.0","brandName":"Tentacle TV","capabilities":["jellyfin.health"]}"#,
    );
    let found = host.ask(json!({ "domain": "rapid", "type": "discover" }));
    assert_eq!(
        found["data"]["servers"],
        json!([{ "serverId": "", "name": null, "address": "http://192.168.1.20:3000",
        "version": "1.50.0", "quickConnect": false }])
    );
    assert_eq!(
        host.datagrams.sent().iter().map(|(port, _)| *port).collect::<Vec<_>>(),
        [7360, 7359]
    );

    let deaf = TestHost::new();
    deaf.datagrams.fail();
    assert_eq!(
        deaf.ask(json!({ "domain": "rapid", "type": "discover" }))["data"],
        json!({ "networkSearched": false, "servers": [] })
    );
}
