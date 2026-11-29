//! Les arrivées annoncées EN DIFFÉRÉ, par la porte, sur le relevé d'un
//! Jellyfin 10.11.11 (`core/contract/jellyfin/discovery_additions.json`, jeton
//! d'un compte non administrateur) : chaque visite reçoit le relevé, privé de
//! ce qui « n'était pas encore arrivé ».

use serde_json::{Value, json};

use crate::extensions::testing::assert_door_parity;
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

/// Le relevé : son adresse (ce qui suit l'hôte) et ses titres, le plus récent d'abord.
fn recorded() -> (String, Vec<Value>) {
    let path =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contract/jellyfin/discovery_additions.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("relevé illisible : {error}"));
    let entry: Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("relevé mal formé : {error}"));
    let items = entry["body"]["Items"].as_array().cloned().unwrap_or_default();
    (entry["path"].as_str().unwrap_or_default().to_owned(), items)
}

/// Un cœur en direct dont Jellyfin répond, visite après visite, ces listes de titres.
fn host_seeing(visits: &[Vec<Value>]) -> TestHost {
    let (path, _) = recorded();
    let host = TestHost::with_direct_session();
    for items in visits {
        host.http
            .json(HttpMethod::Get, &path, 200, &json!({ "Items": items }).to_string());
    }
    host
}

fn without(items: &[Value], absent: impl Fn(usize, &Value) -> bool) -> Vec<Value> {
    items
        .iter()
        .enumerate()
        .filter(|(index, item)| !absent(*index, item))
        .map(|(_, item)| item.clone())
        .collect()
}

fn visit(host: &TestHost, lang: &str) -> Value {
    let reply = host.ask(json!({ "domain": "discovery", "type": "checkAdditions", "lang": lang }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["checked"], true);
    reply["data"]["announcement"].clone()
}

#[test]
fn the_first_visit_takes_its_bearings_then_only_what_arrived_is_announced() {
    let (_, all) = recorded();
    assert_eq!(all.len(), 33);
    // Première visite : les deux films les plus récents ne sont pas encore là.
    let host = host_seeing(&[without(&all, |index, _| index < 2), all.clone()]);
    assert_eq!(visit(&host, "fr"), Value::Null, "la première visite ne dit rien");
    let announcement = visit(&host, "fr");
    assert_eq!(announcement["title"], "2 nouveautés sur Tentacle TV");
    assert_eq!(announcement["body"], "Plan 9 from Outer Space · Charade");
    // Plusieurs contenus : pas de fiche à ouvrir — les données de la notification poussée d'aujourd'hui.
    assert_eq!(announcement["data"], json!({ "type": "library_added" }));
    // Rien de neuf ensuite : ce qui a été annoncé ne l'est pas deux fois.
    assert_eq!(visit(&host, "fr"), Value::Null);
    assert_eq!(visit(&host, "fr"), Value::Null);
}

#[test]
fn one_film_is_announced_by_its_name_and_opens_its_page() {
    let (_, all) = recorded();
    let host = host_seeing(&[without(&all, |index, _| index == 0), all.clone()]);
    visit(&host, "fr");
    let announcement = visit(&host, "fr");
    assert_eq!(announcement["title"], "Plan 9 from Outer Space");
    assert_eq!(announcement["body"], "est sorti sur Tentacle TV");
    let id = all[0]["Id"].clone();
    assert_eq!(
        announcement["data"],
        json!({ "type": "library_added", "refId": id, "target": { "kind": "item", "itemId": id } })
    );

    let english = host_seeing(&[without(&all, |index, _| index == 0), all.clone()]);
    visit(&english, "en");
    assert_eq!(visit(&english, "en")["body"], "Now on Tentacle TV");
}

#[test]
fn the_episodes_of_a_season_make_one_announcement_that_opens_the_series() {
    let (_, all) = recorded();
    let cowboy = |_: usize, item: &Value| item["SeriesName"] == "Cowboy Bebop";
    let host = host_seeing(&[without(&all, cowboy), all.clone()]);
    visit(&host, "fr");
    let announcement = visit(&host, "fr");
    assert_eq!(announcement["title"], "Cowboy Bebop — Saison 1 (2 épisodes)");
    assert_eq!(announcement["body"], "est sortie sur Tentacle TV");
    let series = all
        .iter()
        .find(|item| item["SeriesName"] == "Cowboy Bebop")
        .map(|item| item["SeriesId"].clone());
    assert_eq!(Some(announcement["data"]["target"]["itemId"].clone()), series);

    // Un épisode isolé se dit « Série S01E01 — Titre ».
    let pioneer = |_: usize, item: &Value| item["SeriesName"] == "Pioneer One";
    let single = host_seeing(&[without(&all, pioneer), all.clone()]);
    visit(&single, "fr");
    assert_eq!(visit(&single, "fr")["title"], "Pioneer One S01E01 — Épisode 1");
}

#[test]
fn a_title_whose_metadata_is_not_ready_waits_for_the_next_visit() {
    let (_, all) = recorded();
    // Le film arrive sans son identité TMDB (Jellyfin l'indexe après coup), puis avec.
    let mut unready = all.clone();
    if let Some(fields) = unready[0].as_object_mut() {
        fields.insert("ProviderIds".to_owned(), json!({}));
    }
    let host = host_seeing(&[without(&all, |index, _| index == 0), unready, all.clone()]);
    visit(&host, "fr");
    assert_eq!(visit(&host, "fr"), Value::Null, "pas prêt : pas annoncé, pas retenu");
    assert_eq!(visit(&host, "fr")["title"], "Plan 9 from Outer Space");
    assert_eq!(visit(&host, "fr"), Value::Null);
}

#[test]
fn an_empty_library_still_takes_its_bearings() {
    let (_, all) = recorded();
    // Rien dans la bibliothèque à la première visite : le premier film qui arrive ensuite s'annonce.
    let host = host_seeing(&[Vec::new(), vec![all[0].clone()]]);
    assert_eq!(visit(&host, "fr"), Value::Null);
    assert_eq!(visit(&host, "fr")["title"], "Plan 9 from Outer Space");
}

#[test]
fn with_a_server_nothing_is_checked_and_without_a_session_it_is_refused() {
    let server = TestHost::with_server_session();
    let reply = server.ask(json!({ "domain": "discovery", "type": "checkAdditions" }));
    assert_eq!(
        reply["data"],
        json!({ "checked": false, "announcement": null }),
        "{reply}"
    );
    assert!(
        !server.http.urls().iter().any(|url| url.contains("/Items")),
        "le serveur pousse : rien à demander"
    );

    let nobody = TestHost::new();
    assert_eq!(
        nobody.ask(json!({ "domain": "discovery", "type": "checkAdditions" }))["code"],
        "no_session"
    );
    // Jellyfin muet : un refus nommé, et rien n'est retenu.
    let down = TestHost::with_direct_session();
    assert_eq!(
        down.ask(json!({ "domain": "discovery", "type": "checkAdditions" }))["code"],
        "unreachable"
    );
}

#[test]
fn the_words_of_an_announcement_are_those_of_the_server() {
    for (kind, at_least) in [
        ("composeItems", 40),
        ("composeRequested", 40),
        ("pushTarget", 20),
        ("releasedSuffix", 4),
    ] {
        assert_door_parity("discovery", kind, at_least);
    }
}
