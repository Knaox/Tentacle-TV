//! La filmographie d'une personne et la feuille des saisons, par la porte : ce que l'extension dit, et les saisons que la
//! bibliothèque A — une saison « virtuelle » de Jellyfin n'est pas là.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response};

fn ask(host: &TestHost, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("extensions"));
    intent.insert("type".to_owned(), json!("titleSeasonSheet"));
    host.ask(Value::Object(intent))
}

fn server() -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/active",
        200,
        r#"[{"pluginId":"ext-a","name":"Atelier","configEnabled":true,
             "titles":{"state":"/titles/state","seasons":"/titles/seasons"}}]"#,
    );
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/titles/seasons",
        200,
        r#"{"seasons":[{"number":1,"requestable":true},{"number":2,"requestable":true},{"number":3,"requestable":true}]}"#,
    );
    host
}

#[test]
fn the_sheet_reads_what_the_extension_says_and_what_the_library_has() {
    let host = server();
    // Jellyfin est joint par le serveur de la session : la route posée vaut quels que soient ses paramètres.
    host.http.handle(|request| {
        request.url.contains("/Shows/abc123/Seasons").then(|| {
            Ok(json_response(
                200,
                r#"{"Items":[{"Id":"s0","IndexNumber":0,"LocationType":"FileSystem"},
                    {"Id":"s1","IndexNumber":1,"LocationType":"FileSystem"},
                    {"Id":"s2","IndexNumber":2,"LocationType":"Virtual"},
                    {"Id":"s9","Name":"Sans numéro"}]}"#,
            ))
        })
    });
    let reply = ask(&host, json!({ "key": "tv:1396", "lang": "fr", "seriesId": "abc123" }));
    assert_eq!(reply["data"]["library"], json!([0, 1]), "{reply}");
    assert_eq!(reply["data"]["answer"]["seasons"].as_array().map(Vec::len), Some(3));
}

#[test]
fn a_title_outside_the_library_or_an_unsafe_id_locks_nothing() {
    let host = server();
    let outside = ask(&host, json!({ "key": "tv:1399", "lang": "fr" }));
    assert_eq!(outside["data"]["library"], json!([]), "{outside}");
    let before = host.http.requests().len();
    let unsafe_id = ask(&host, json!({ "key": "tv:1399", "lang": "fr", "seriesId": "../Users" }));
    assert_eq!(unsafe_id["data"]["library"], json!([]));
    // Seule l'extension a été relue : aucune adresse de Jellyfin bâtie d'un identifiant douteux.
    assert!(
        host.http.requests()[before..]
            .iter()
            .all(|request| !request.url.contains("/Shows/"))
    );
}

#[test]
fn a_filmography_asks_only_the_extensions_that_declare_it_and_drops_what_the_library_has() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/active",
        200,
        r#"[{"pluginId":"ext-a","name":"Atelier","configEnabled":true,"search":{"path":"/search","person":"/search/person"}},
            {"pluginId":"ext-c","name":"Sans personne","configEnabled":true,"search":{"path":"/find"}}]"#,
    );
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/search/person",
        200,
        r#"{"query":"x","correction":null,"complete":true,"items":[
          {"id":"movie:1","kind":"movie","tmdbId":1,"title":"Un film","year":2001,"subtitle":null,"imageUrl":null,"href":"/discover?media=movie:1","badge":null},
          {"id":"movie:2","kind":"movie","tmdbId":2,"title":"Déjà là","year":2002,"subtitle":null,"imageUrl":null,"href":"/discover?media=movie:2","badge":null}]}"#,
    );
    let mut intent = json!({ "domain": "extensions", "type": "externalFilmography",
        "person": { "name": "Ada Lumière", "tmdbId": "6384", "role": "Director" },
        "lang": "fr", "limit": 20, "fallbackLabel": "Ailleurs",
        "library": [{ "name": "Déjà là", "year": 2002 }] });
    let reply = host.ask(intent.take());
    let data = &reply["data"];
    assert_eq!(data["available"], true, "{reply}");
    assert_eq!(data["retryMs"], Value::Null);
    assert_eq!(data["results"].as_array().map(Vec::len), Some(1));
    assert_eq!(data["results"][0]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(data["results"][0]["items"][0]["id"], "movie:1");
    let sent = host.http.last().expect("une requête");
    assert_eq!(
        sent.url,
        "https://tentacle.test/api/plugins/ext-a/search/person?name=Ada+Lumi%C3%A8re&lang=fr&limit=20&tmdb=6384&role=Director"
    );
    // L'extension sans route de personne n'a rien reçu.
    assert!(
        host.http
            .requests()
            .iter()
            .all(|request| !request.url.contains("/ext-c/"))
    );
}
