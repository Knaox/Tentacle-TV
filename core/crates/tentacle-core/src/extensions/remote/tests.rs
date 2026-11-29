//! La partie active, éprouvée par la porte contre un serveur de doublure : la
//! porte des titres, leurs états par paquets, la demande, les saisons, les
//! trous, les titres attendus, une passe de recherche — et le mode direct.
//! L'extension de ces essais n'a pas de nom propre : seul son contrat compte.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const ACTIVE: &str = r#"[
 {"pluginId":"ext-a","name":"Atelier — sous-titre","configEnabled":true,
  "titles":{"state":"/titles/state","request":"/titles/request","access":"/titles/access",
            "mine":"/titles/mine","seasons":"/titles/seasons","gaps":"/titles/gaps"},
  "search":{"path":"/search/provider","types":["movie","series"],"labels":{"fr":"Pas encore là"}}},
 {"pluginId":"ext-b","name":"Autre","configEnabled":true,"music":{"search":"/music/search"}}]"#;

fn server() -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    host
}

fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("extensions"));
    intent.insert("type".to_owned(), json!(kind));
    host.ask(Value::Object(intent))
}

#[test]
fn the_gate_says_what_the_account_may_do_and_names_the_source_from_its_manifest() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/titles/access",
        200,
        r#"{"request":true}"#,
    );
    let gate = ask(&host, "titlesGate", json!({}));
    assert_eq!(
        gate["data"],
        json!({ "available": true, "canRequest": true, "seasons": true, "gaps": true, "mine": true, "source": "Atelier" }),
        "{gate}"
    );
    // La liste des extensions est gardée : une seconde question ne la relit pas.
    ask(&host, "titlesGate", json!({}));
    assert_eq!(host.http.count(HttpMethod::Get, "/api/plugins/active"), 1);
    // Une extension vient de changer : la liste se relit.
    ask(&host, "extensionsChanged", json!({}));
    ask(&host, "titlesGate", json!({}));
    assert_eq!(host.http.count(HttpMethod::Get, "/api/plugins/active"), 2);
}

#[test]
fn an_account_the_extension_refuses_sees_the_states_but_no_request() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/titles/access",
        200,
        r#"{"request":false}"#,
    );
    let gate = ask(&host, "titlesGate", json!({}));
    assert_eq!(gate["data"]["available"], true);
    for key in ["canRequest", "seasons", "gaps"] {
        assert_eq!(gate["data"][key], false, "{key}");
    }
    // Réponse illisible : fermé à l'échec.
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/titles/access",
        200,
        r#"{"request":"oui"}"#,
    );
    assert_eq!(ask(&host, "titlesGate", json!({}))["data"]["canRequest"], false);
}

#[test]
fn without_a_server_or_without_a_title_source_nothing_exists() {
    let direct = TestHost::with_direct_session();
    let gate = ask(&direct, "titlesGate", json!({}));
    assert_eq!(gate["data"]["available"], false, "{gate}");
    assert_eq!(ask(&direct, "myTitles", json!({ "lang": "fr" }))["data"], json!([]));
    assert!(direct.http.requests().is_empty(), "le mode direct ne demande rien");

    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/active",
        200,
        r#"[{"pluginId":"ext-b","configEnabled":true,"music":{"search":"/s"}}]"#,
    );
    assert_eq!(ask(&host, "titlesGate", json!({}))["data"]["available"], false);
    let states = ask(&host, "titleStates", json!({ "keys": ["movie:603"], "lang": "fr" }));
    assert_eq!(states["data"], json!({}));
    assert_eq!(
        ask(&host, "titleRequest", json!({ "key": "movie:603", "lang": "fr" }))["data"],
        Value::Null
    );
}

#[test]
fn states_leave_in_batches_and_an_unreadable_key_is_skipped() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/titles/state",
        200,
        r#"{"items":{"movie:603":{"badge":null,"request":{"mode":"direct","label":"Demander"},
            "page":{"label":"Voir","href":"/discover?media=movie:603"}},
          "tv:1399":{"badge":{"label":"Demandé","tone":"info"},"request":{"mode":"open","label":"Choisir","href":"/discover?request=tv:1399"}}}}"#,
    );
    let reply = ask(
        &host,
        "titleStates",
        json!({ "keys": ["movie:603", "série:1", "tv:1399"], "lang": "fr" }),
    );
    assert_eq!(reply["data"]["movie:603"]["request"]["mode"], "direct", "{reply}");
    assert_eq!(reply["data"]["tv:1399"]["badge"]["label"], "Demandé");
    assert_eq!(reply["data"]["tv:1399"]["request"]["href"], "/discover?request=tv:1399");
    let sent = host.http.last().expect("une requête");
    assert_eq!(
        sent.url,
        "https://tentacle.test/api/plugins/ext-a/titles/state?keys=movie%3A603%2Ctv%3A1399&lang=fr"
    );
    // 61 clés : deux questions (60 au plus par adresse).
    let many: Vec<String> = (1..=61).map(|id| format!("movie:{id}")).collect();
    let before = host.http.count(HttpMethod::Get, "/api/plugins/ext-a/titles/state");
    ask(&host, "titleStates", json!({ "keys": many, "lang": "fr" }));
    assert_eq!(
        host.http.count(HttpMethod::Get, "/api/plugins/ext-a/titles/state"),
        before + 2
    );
}

#[test]
fn a_request_posts_the_body_clients_write_today_and_reads_the_words_of_the_extension() {
    let host = server();
    host.http.json(
        HttpMethod::Post,
        "/api/plugins/ext-a/titles/request",
        200,
        r#"{"ok":true,"message":"« Dune » est demandé.","state":{"badge":{"label":"Demandé","tone":"info"},"request":null}}"#,
    );
    let reply = ask(
        &host,
        "titleRequest",
        json!({ "key": "tv:1399", "lang": "fr", "seasons": [1, 2] }),
    );
    assert_eq!(reply["data"]["kind"], "done", "{reply}");
    assert_eq!(reply["data"]["ok"], true);
    assert_eq!(reply["data"]["message"], "« Dune » est demandé.");
    assert_eq!(reply["data"]["state"]["badge"]["label"], "Demandé");
    let sent = host.http.last().expect("une requête");
    assert_eq!(sent.url, "https://tentacle.test/api/plugins/ext-a/titles/request");
    assert_eq!(
        sent.body.as_deref().map(String::from_utf8_lossy).as_deref(),
        Some(r#"{"mediaType":"tv","tmdbId":1399,"lang":"fr","seasons":[1,2]}"#)
    );
    // Une clé illisible ne part pas.
    let before = host.http.requests().len();
    assert_eq!(
        ask(&host, "titleRequest", json!({ "key": "tv:0", "lang": "fr" }))["data"],
        Value::Null
    );
    assert_eq!(host.http.requests().len(), before);
}

#[test]
fn seasons_gaps_and_awaited_titles_are_read_through_the_declared_routes() {
    let host = server();
    let seasons = r#"{"seasons":[{"number":1,"name":"Saison 1","episodeCount":7,"badge":{"label":"Disponible","tone":"success"},"requestable":false},
        {"number":3,"name":"Saison 3","episodeCount":13,"badge":null,"requestable":true}]}"#;
    host.http
        .json(HttpMethod::Get, "/api/plugins/ext-a/titles/seasons", 200, seasons);
    let reply = ask(&host, "titleSeasons", json!({ "key": "tv:1396", "lang": "fr" }));
    assert_eq!(reply["data"]["seasons"][1]["requestable"], true, "{reply}");
    assert_eq!(reply["data"]["failure"], Value::Null);
    // Un film n'a pas de saisons : rien n'est demandé.
    assert_eq!(
        ask(&host, "titleSeasons", json!({ "key": "movie:603", "lang": "fr" }))["data"],
        Value::Null
    );

    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/titles/gaps",
        200,
        &format!(
            r#"{{"items":{{"tv:1396":{seasons},"tv:30991":{{"seasons":[{{"number":1,"requestable":false}}]}}}}}}"#
        ),
    );
    let gaps = ask(
        &host,
        "titleGaps",
        json!({ "keys": ["tv:1396", "tv:30991", "movie:603"], "lang": "fr" }),
    );
    // Seules les saisons qui se demandent encore ; une série sans trou demandable n'y est pas.
    assert_eq!(gaps["data"]["tv:1396"].as_array().map(Vec::len), Some(1), "{gaps}");
    assert_eq!(gaps["data"]["tv:1396"][0]["number"], 3);
    assert!(gaps["data"].get("tv:30991").is_none());

    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/titles/mine",
        200,
        r#"{"items":[{"key":"movie:603","title":"The Matrix","year":1999,"imageUrl":"https://image.tmdb.org/t/p/w185/a.jpg",
            "seasons":null,"state":"arriving","percent":42,"etaSeconds":120}]}"#,
    );
    let mine = ask(&host, "myTitles", json!({ "lang": "fr" }));
    assert_eq!(mine["data"][0]["state"], "arriving", "{mine}");
    assert_eq!(mine["data"][0]["tmdbId"], 603);
}

fn search(host: &TestHost, fields: Value) -> Value {
    let mut ask_fields = json!({ "lang": "fr", "limit": 18, "fallbackLabel": "Ailleurs" });
    if let (Some(base), Some(extra)) = (ask_fields.as_object_mut(), fields.as_object()) {
        base.extend(extra.clone());
    }
    ask(host, "externalSearch", ask_fields)
}

#[test]
fn a_search_pass_names_its_section_drops_library_twins_and_says_when_to_come_back() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/search/provider",
        200,
        r#"{"query":"dune","correction":null,"complete":false,"items":[
          {"id":"movie:438631","kind":"movie","tmdbId":438631,"title":"Dune","year":2021,"subtitle":"Film · 2021","imageUrl":null,"href":"/discover?media=movie:438631","badge":null},
          {"id":"movie:841","kind":"movie","tmdbId":841,"title":"Dune","year":1984,"subtitle":"Film · 1984","imageUrl":null,"href":"/discover?media=movie:841","badge":null},
          {"id":"tv:90228","kind":"series","tmdbId":90228,"title":"Dune : Prophétie","year":2024,"subtitle":"Série","imageUrl":null,"href":"/discover?media=tv:90228","badge":null}]}"#,
    );
    let pass = search(
        &host,
        json!({ "query": " dune ", "library": [{ "name": "Dune", "year": 1984 }] }),
    );
    let data = &pass["data"];
    assert_eq!(data["available"], true, "{pass}");
    assert_eq!(data["settling"], true);
    assert_eq!(data["retryMs"], 450);
    let section = &data["results"][0];
    assert_eq!(section["provider"]["label"], "Pas encore là");
    assert_eq!(section["provider"]["source"], "Atelier");
    // Le « Dune » de 1984 est dans la bibliothèque : jamais proposé une seconde fois.
    let ids: Vec<&str> = section["items"]
        .as_array()
        .map(|items| items.iter().filter_map(|item| item["id"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(ids, ["movie:438631", "tv:90228"]);
    let sent = host.http.last().expect("une requête");
    assert_eq!(
        sent.url,
        "https://tentacle.test/api/plugins/ext-a/search/provider?q=dune&lang=fr&limit=18"
    );

    // Un onglet : son type seulement, dit à l'extension ET filtré ici.
    let movies = search(&host, json!({ "query": "dune", "kind": "movie" }));
    assert_eq!(movies["data"]["results"][0]["items"].as_array().map(Vec::len), Some(2));
    assert!(host.http.last().is_some_and(|sent| sent.url.ends_with("&type=movie")));

    // La dernière relecture permise est définitive : plus de retour.
    let last = search(&host, json!({ "query": "dune", "updates": 5 }));
    assert_eq!(last["data"]["settling"], false, "{last}");
    assert_eq!(last["data"]["retryMs"], Value::Null);
}

#[test]
fn a_search_too_short_or_without_a_searching_extension_asks_nothing() {
    let host = server();
    let before = host.http.requests().len();
    let short = search(&host, json!({ "query": "d" }));
    assert_eq!(short["data"]["available"], true);
    assert_eq!(short["data"]["results"], json!([]));
    // Seule la liste des extensions a été lue.
    assert_eq!(host.http.requests().len(), before + 1);

    let direct = TestHost::with_direct_session();
    let none = search(&direct, json!({ "query": "dune" }));
    assert_eq!(none["data"]["available"], false, "{none}");
    assert!(direct.http.requests().is_empty());
}
