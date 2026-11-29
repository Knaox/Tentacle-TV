//! La découverte, éprouvée PAR LA PORTE : « Pour vous » en direct sur des
//! réponses de Jellyfin ENREGISTRÉES (`core/contract/jellyfin/discovery_*`,
//! relevées avec le jeton d'un compte non administrateur), la page du serveur
//! relayée telle quelle, et la parité des règles pures avec le TypeScript.

use serde_json::{Value, json};

use crate::extensions::testing::assert_door_parity;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

const RECORDED: &[&str] = &[
    "discovery_loved",
    "discovery_watched",
    "discovery_series",
    "discovery_similar_1",
    "discovery_similar_2",
    "discovery_similar_3",
    "discovery_similar_4",
    "discovery_similar_5",
    "discovery_similar_6",
    "discovery_best_unplayed",
];

fn direct_host() -> TestHost {
    direct_host_without("")
}

/// Le même, sans l'une des réponses enregistrées (pour la remplacer).
fn direct_host_without(skipped: &str) -> TestHost {
    let host = TestHost::with_direct_session();
    // Les préférences du compte (« Ne plus me proposer ») : un rangement vide, rien d'écarté.
    host.http.handle(|request| {
        path_and_query(&request.url)
            .starts_with("/DisplayPreferences/tentacle")
            .then(|| Ok(json_response(200, r#"{"Id":"tentacle","CustomPrefs":{}}"#)))
    });
    // Aucune personne aimée (les favoris parmi les personnes) : pas de rangée « Avec {acteur} ».
    host.http
        .json(crate::host::HttpMethod::Get, "/Persons", 200, r#"{"Items":[]}"#);
    for file in RECORDED.iter().filter(|file| **file != skipped) {
        host.http.replay(&format!("jellyfin/{file}.json"));
    }
    host
}

fn reco_page(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "discovery", "type": "recoPage" }))
}

fn titles(row: &Value) -> Vec<&str> {
    row["items"]
        .as_array()
        .map(|items| items.iter().filter_map(|item| item["title"].as_str()).collect())
        .unwrap_or_default()
}

#[test]
fn without_a_server_the_page_is_computed_from_what_jellyfin_tells_the_account() {
    let host = direct_host();
    let reply = reco_page(&host);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["provider"], "jellyfin");
    let page = &reply["data"]["page"];
    assert_eq!(page["state"], "ready");
    // Aimés : Metropolis, Sintel ; vus : Metropolis, Nosferatu, Le Kid, Big Buck Bunny, et la série
    // Breaking Bad (que `Filters=IsPlayed` ne rend pas) → 6 titres font le goût.
    assert_eq!(page["signalCount"], 6);
    assert_eq!(page["personalized"], true);
    assert_eq!(page["tmdbConfigured"], true);
    assert_eq!(page["filter"], Value::Null);
    assert_eq!(page["generatedAt"], "2026-11-12T00:00:00.000Z");

    let rows = page["rows"].as_array().map(Vec::as_slice).unwrap_or_default();
    let keys: Vec<&str> = rows.iter().filter_map(|row| row["key"].as_str()).collect();
    assert_eq!(keys, ["forYou", "bestOfLibrary"]);
    // Le mélange, le meilleur d'abord : ce que plusieurs graines désignent passe devant.
    assert_eq!(
        titles(&rows[0]),
        [
            "Elephants Dream",
            "Caminandes: Llama Drama",
            "Agent 327: Operation Barbershop",
            "Tears of Steel",
            "La Nuit des morts-vivants",
            "Sherlock Junior",
            "Cosmos Laundromat",
            "Le Mécano de la Générale",
            "Sprite Fright",
            "Plan 9 from Outer Space",
            "La Dame du vendredi",
            "Coffee Run",
        ]
    );
    let first = &rows[0]["items"][0];
    assert_eq!(first["key"], "movie:9761");
    assert_eq!(first["mediaType"], "movie");
    assert_eq!(first["source"], "library");
    assert_eq!(first["posterPath"], Value::Null);
    assert!(first["jellyfinItemId"].is_string());
    assert_eq!(first["score"], 1.525);
    // Cité : les graines qui le désignent le plus — une aimée parmi elles, donc « aimé ».
    assert_eq!(first["why"][0]["kind"], "similarTo");
    assert_eq!(first["why"][0]["signal"], "loved");
    let cited: Vec<&str> = first["why"][0]["titles"]
        .as_array()
        .map(|list| list.iter().filter_map(|t| t["title"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(cited, ["Sintel", "Big Buck Bunny", "Metropolis"]);
    assert_eq!(first["reasons"], json!([{ "kind": "seed", "seedTitle": "Sintel" }]));
    // Un titre que seules des graines VUES désignent le dit.
    let horror = &rows[0]["items"][4];
    assert_eq!(horror["why"][0]["signal"], "watched");
    assert_eq!(page["featured"]["item"]["key"], "movie:9761");
    assert_eq!(page["featured"]["rowKey"], "forYou");
}

#[test]
fn a_watched_title_a_seed_and_a_repeated_title_never_come_back() {
    let host = direct_host();
    let reply = reco_page(&host);
    let rows = reply["data"]["page"]["rows"].as_array().cloned().unwrap_or_default();
    let all: Vec<&str> = rows.iter().flat_map(titles).collect();
    // Vus (Jellyfin les rend parmi les « proches ») et graines : jamais recommandés.
    for gone in [
        "Metropolis",
        "Sintel",
        "Nosferatu",
        "Le Kid",
        "Big Buck Bunny",
        "Breaking Bad",
    ] {
        assert!(!all.contains(&gone), "{gone} est sur la page : {all:?}");
    }
    let mut once = all.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), all.len(), "un titre paraît deux fois : {all:?}");
    // Les mieux notés jamais vus, au-dessus de 7. Jellyfin y rend aussi la série VUE (Breaking Bad,
    // `Played: true`) : elle est écartée ; la suivante ouvre la rangée.
    assert_eq!(rows[1]["items"][0]["title"], "Cowboy Bebop");
    assert_eq!(rows[1]["items"][0]["mediaType"], "tv");
    assert_eq!(
        rows[1]["items"][0]["why"],
        json!([{ "kind": "acclaimed", "rating": 8.5 }])
    );
    for item in rows[1]["items"].as_array().map(Vec::as_slice).unwrap_or_default() {
        assert!(
            item["voteAverage"].as_f64().is_some_and(|rating| rating >= 7.0),
            "{item}"
        );
    }
}

#[test]
fn the_list_is_not_a_taste_and_no_key_ever_leaves_the_device() {
    let host = direct_host();
    let reply = reco_page(&host);
    assert_eq!(reply["status"], "ok");
    let urls = host.http.urls();
    // Trois listes du compte, une requête par graine (six), les mieux notés, les titres écartés
    // par le compte (ses préférences, chez Jellyfin), et ses personnes aimées (ses favoris parmi
    // les personnes, pour les rangées « Avec {acteur} ») : rien d'autre.
    assert_eq!(urls.len(), 12, "{urls:#?}");
    for url in &urls {
        assert!(url.starts_with("https://jellyfin.test/"), "hors de Jellyfin : {url}");
        assert!(!url.contains("Likes"), "Ma liste a été demandée : {url}");
        assert!(
            !url.to_lowercase().contains("api_key") && !url.to_lowercase().contains("tmdb"),
            "{url}"
        );
    }
    // Charade est dans Ma liste : ni graine, ni poids — il reste un titre comme un autre.
    let rows = reply["data"]["page"]["rows"].as_array().cloned().unwrap_or_default();
    assert!(!titles(&rows[0]).contains(&"Charade"));
    assert!(titles(&rows[1]).contains(&"Charade"));
    let cited: Vec<String> = rows[0]["items"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .flat_map(|item| item["why"][0]["titles"].as_array().cloned().unwrap_or_default())
                .filter_map(|t| t["title"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    assert!(!cited.contains(&"Charade".to_owned()));
}

#[test]
fn an_account_without_taste_only_gets_the_best_of_the_library() {
    let host = TestHost::with_direct_session();
    host.http.replay("jellyfin/discovery_best_unplayed.json");
    let items = format!("/Users/{TEST_USER_ID}/Items");
    host.http.json(HttpMethod::Get, &items, 200, r#"{"Items":[]}"#);
    let reply = reco_page(&host);
    let page = &reply["data"]["page"];
    assert_eq!(page["state"], "cold", "{reply}");
    assert_eq!(page["signalCount"], 0);
    assert_eq!(page["personalized"], false);
    let keys: Vec<&str> = page["rows"]
        .as_array()
        .map(|rows| rows.iter().filter_map(|row| row["key"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(keys, ["bestOfLibrary"]);
    assert!(page.get("featured").is_none());
}

#[test]
fn a_seed_that_no_longer_exists_is_skipped_and_an_outage_is_a_named_refusal() {
    let host = direct_host_without("discovery_similar_2");
    host.http.json(
        HttpMethod::Get,
        "/Items/00000000000000000000000000000103/Similar",
        404,
        "",
    );
    let reply = reco_page(&host);
    assert_eq!(reply["status"], "ok", "{reply}");
    let rows = reply["data"]["page"]["rows"].as_array().cloned().unwrap_or_default();
    // Sans les proches de Sintel, Caminandes ne tient plus que par Big Buck Bunny.
    assert_eq!(titles(&rows[0])[0], "Elephants Dream");
    assert!(
        titles(&rows[0])
            .iter()
            .position(|title| *title == "Caminandes: Llama Drama")
            .is_some_and(|rank| rank > 3)
    );

    let down = TestHost::with_direct_session();
    let refused = reco_page(&down);
    assert_eq!(refused["status"], "refused");
    assert_eq!(refused["code"], "unreachable", "{refused}");
    let nobody = TestHost::new();
    assert_eq!(reco_page(&nobody)["code"], "no_session");
}

#[test]
fn with_a_server_its_page_is_relayed_untouched() {
    let host = TestHost::with_server_session();
    host.http.replay("tentacle/reco_page.ok.json");
    let reply = host.ask(json!({ "domain": "discovery", "type": "recoPage", "providers": [8, 3, 8, 0], "trendingNow": true, "themedRows": true }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["provider"], "tentacle");
    let page = &reply["data"]["page"];
    // Rien n'est lu ni perdu : ni la raison inconnue, ni le champ d'un serveur plus récent.
    assert_eq!(page["rows"][0]["items"][0]["why"][0]["kind"], "raisonDeDemain");
    assert_eq!(page["champDeDemain"], json!({ "garde": true }));
    assert_eq!(page["rows"][0]["items"][0]["match"], 87);
    let asked: Vec<String> = host
        .http
        .urls()
        .into_iter()
        .filter(|url| url.contains("/api/reco/page"))
        .collect();
    assert_eq!(
        asked,
        ["https://tentacle.test/api/reco/page?providers=3,8&themes=1&trendingNow=1"]
    );
    // Aucune requête de calcul direct : le serveur fait foi.
    assert!(!host.http.urls().iter().any(|url| url.contains("/Similar")));
}

#[test]
fn pure_rules_answer_like_the_typescript() {
    for (kind, at_least) in [
        ("normalizeProviderFilter", 8),
        ("recoFilterKey", 4),
        ("recoPageKey", 4),
        ("recoPageQuery", 8),
        ("removeRecoItem", 6),
        ("wantsTrendingHead", 10),
        ("parseTrailerPreviewDelay", 16),
        ("trailerPreviewTimingFor", 6),
        ("previewSessionDwellLeft", 5),
        ("shouldShowTrailerHint", 10),
        ("describeTrailerReadiness", 8),
    ] {
        assert_door_parity("discovery", kind, at_least);
    }
}
