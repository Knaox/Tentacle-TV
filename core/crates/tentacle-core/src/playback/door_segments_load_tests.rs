//! Le chargement des passages d'un titre, éprouvé PAR LA PORTE dans les deux
//! modes : le résolveur du serveur Tentacle relu tel quel, et, en direct, les
//! sources demandées à Jellyfin (lesquelles, dans quel ordre) puis résolues ici.

use serde_json::{Value, json};

use super::door_net_testing::{Mode, both_modes};
use super::door_testing::same_json;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_TOKEN, TEST_USER_ID, TestHost};

const EPISODE_TICKS: i64 = 14_400_000_000;

fn direct() -> Mode {
    let [direct, _] = both_modes();
    direct
}

fn load(mode: &Mode, item_id: &str) -> Value {
    mode.ask(json!({ "type": "loadSegments", "itemId": item_id }))
}

fn get(mode: &Mode, path: &str, body: Value) {
    mode.answer(HttpMethod::Get, path, 200, &body.to_string());
}

/// Les trois premières demandes : le titre, l'API native, les ancêtres.
fn first_asks(item_id: &str) -> Vec<String> {
    vec![
        format!("GET /Items/{item_id}?userId={TEST_USER_ID}&fields=Chapters"),
        format!("GET /MediaSegments/{item_id}"),
        format!("GET /Items/{item_id}/Ancestors?userId={TEST_USER_ID}"),
    ]
}

/// Ce que le résolveur pur rend des mêmes sources : le chargement n'y ajoute rien.
fn resolved(mode: &Mode, item_id: &str, runtime_ms: i64, sources: Value, library_id: Value) -> Value {
    mode.ask(json!({
        "type": "resolveSegments", "itemId": item_id, "runtimeMs": runtime_ms, "sources": sources,
        "resolvedAt": "2026-11-12T00:00:00.000Z", "libraryId": library_id,
    }))
}

#[test]
fn in_direct_the_core_asks_jellyfin_and_resolves_like_the_server() {
    let mode = direct();
    let native = json!({ "TotalRecordCount": 2, "Items": [
        { "Id": "s1", "ItemId": "ep1", "Type": "Intro", "StartTicks": 100_000_000, "EndTicks": 700_000_000 },
        { "Id": "s2", "ItemId": "ep1", "Type": "Outro", "StartTicks": 13_500_000_000_i64, "EndTicks": EPISODE_TICKS },
    ] });
    let chapters = json!([{ "StartPositionTicks": 0, "Name": "Chapitre 1", "ImageTag": "x" }]);
    get(
        &mode,
        "/Items/ep1",
        json!({ "Id": "ep1", "Type": "Episode", "RunTimeTicks": EPISODE_TICKS, "Chapters": chapters }),
    );
    get(&mode, "/MediaSegments/ep1", native.clone());
    let ancestors = json!([
        { "Type": "Season", "Id": "saison" }, { "Type": "Series", "Id": "serie" },
        { "Type": "CollectionFolder", "Id": "bib-series" }, { "Type": "AggregateFolder", "Id": "racine" },
    ]);
    get(&mode, "/Items/ep1/Ancestors", ancestors);

    let segments = load(&mode, "ep1");
    assert_eq!(segments["itemId"], "ep1");
    assert_eq!(segments["libraryId"], "bib-series");
    // L'heure de la résolution est celle de l'hôte, en ISO.
    assert_eq!(segments["resolvedAt"], "2026-11-12T00:00:00.000Z");
    let intro = json!({
        "type": "Intro", "startMs": 10_000, "endMs": 70_000, "source": "jellyfin",
        "endsAtMediaEnd": false, "hasContentAfter": true,
    });
    assert!(same_json(&segments["segments"][0], &intro), "{segments}");
    assert_eq!(segments["segments"][1]["endsAtMediaEnd"], true);
    let sources = json!({ "mediaSegments": native, "chapters": [{ "StartPositionTicks": 0, "Name": "Chapitre 1" }] });
    let pure = resolved(&mode, "ep1", 1_440_000, sources, json!("bib-series"));
    assert!(same_json(&segments, &pure), "{segments}\n{pure}");
    // L'API native a parlé : le greffon n'est pas consulté.
    assert_eq!(mode.sent_lines(), first_asks("ep1"));
    mode.assert_authenticated();
}

#[test]
fn an_episode_the_native_api_ignores_asks_the_plugin_dictionary_then_its_timestamps() {
    let mode = direct();
    let episode = |id: &str| json!({ "Id": id, "Type": "Episode", "RunTimeTicks": EPISODE_TICKS });
    for item_id in ["ep2", "ep3", "ep4"] {
        get(&mode, &format!("/Items/{item_id}/Ancestors"), json!([]));
    }
    // Le dictionnaire répond : les propriétés nommées ne sont pas demandées.
    get(&mode, "/Items/ep2", episode("ep2"));
    get(
        &mode,
        "/MediaSegments/ep2",
        json!({ "Items": [], "TotalRecordCount": 0 }),
    );
    let dict = json!({
        "Introduction": { "EpisodeId": "ep2", "Start": 12.5, "End": 80.25, "Valid": true },
        "Credits": { "EpisodeId": "ep2", "Start": 1_350, "End": 1_440 },
    });
    get(&mode, "/Episode/ep2/IntroSkipperSegments", dict.clone());
    let segments = load(&mode, "ep2");
    let mut asked = first_asks("ep2");
    asked.push("GET /Episode/ep2/IntroSkipperSegments".to_owned());
    assert_eq!(mode.sent_lines(), asked);
    assert_eq!(
        segments["segments"][0]["startMs"].as_f64(),
        Some(12_500.0),
        "{segments}"
    );
    assert_eq!(segments["segments"][0]["endMs"].as_f64(), Some(80_250.0));
    let pure = resolved(&mode, "ep2", 1_440_000, json!({ "pluginDict": dict }), Value::Null);
    assert!(same_json(&segments, &pure), "{segments}\n{pure}");

    // Un dictionnaire sans fin exploitable (ou absent) : les propriétés nommées.
    for (item_id, dict) in [
        ("ep3", Some(json!({ "Introduction": { "Start": 0, "End": 0 } }))),
        ("ep4", None),
    ] {
        let from = mode.sent().len();
        get(&mode, &format!("/Items/{item_id}"), episode(item_id));
        mode.answer(HttpMethod::Get, &format!("/MediaSegments/{item_id}"), 404, "");
        match dict {
            Some(dict) => get(&mode, &format!("/Episode/{item_id}/IntroSkipperSegments"), dict),
            None => mode.answer(
                HttpMethod::Get,
                &format!("/Episode/{item_id}/IntroSkipperSegments"),
                404,
                "",
            ),
        }
        let timestamps = json!({ "introduction": { "episodeId": item_id, "start": 5, "end": 65 }, "credits": null });
        get(&mode, &format!("/Episode/{item_id}/Timestamps"), timestamps);
        let segments = load(&mode, item_id);
        assert_eq!(segments["segments"][0]["type"], "Intro", "{item_id} : {segments}");
        assert_eq!(segments["segments"][0]["endMs"].as_f64(), Some(65_000.0));
        assert_eq!(
            mode.sent_lines()[from + 3..],
            [
                format!("GET /Episode/{item_id}/IntroSkipperSegments"),
                format!("GET /Episode/{item_id}/Timestamps"),
            ]
        );
    }
}

#[test]
fn a_silent_source_does_not_break_the_others_and_a_silent_jellyfin_gives_an_empty_contract() {
    let mode = direct();
    // Un film : jamais le greffon. L'API native et les ancêtres ne répondent
    // pas ; les chapitres nommés du disque donnent le générique.
    let chapters = json!([
        { "StartPositionTicks": 0, "Name": "Prologue" },
        { "StartPositionTicks": 6_000_000_000_i64, "Name": "Acte 1" },
        { "StartPositionTicks": 9_999, "Name": null },
        { "StartPositionTicks": 69_000_000_000_i64, "Name": "End Credits" },
    ]);
    get(
        &mode,
        "/Items/film",
        json!({ "Id": "film", "Type": "Movie", "RunTimeTicks": 72_000_000_000_i64, "Chapters": chapters }),
    );
    mode.answer(HttpMethod::Get, "/MediaSegments/film", 404, "");
    mode.answer(HttpMethod::Get, "/Items/film/Ancestors", 500, "{}");
    let segments = load(&mode, "film");
    assert_eq!(mode.sent_lines(), first_asks("film"));
    assert_eq!(segments["libraryId"], Value::Null);
    let outro = json!({
        "type": "Outro", "startMs": 6_900_000, "endMs": 7_200_000, "source": "chapters",
        "endsAtMediaEnd": true, "hasContentAfter": false,
    });
    assert!(same_json(&segments["segments"], &json!([outro])), "{segments}");

    // Jellyfin entièrement muet : le contrat vide, jamais un refus. Chaque
    // source a eu son échelle de reprises, pas plus (6,5 s sous les 8 s).
    let silent = load(&mode, "absent");
    assert_eq!(silent["itemId"], "absent");
    assert_eq!(silent["segments"], json!([]));
    assert_eq!(silent["runtimeMs"].as_f64(), Some(0.0));
    assert_eq!(silent["resolvedAt"], "2026-11-12T00:00:06.500Z", "{silent}");
}

#[test]
fn with_a_tentacle_server_its_resolver_answers_and_jellyfin_is_not_asked() {
    let [_, mode] = both_modes();
    let path = "/api/playback/segments/film";
    let contract = json!({
        "version": 1, "itemId": "film", "runtimeMs": 7_200_000, "libraryId": "bib-films",
        "resolvedAt": "2026-11-12T10:00:00.000Z", "analysisPending": true,
        "segments": [
            { "type": "Outro", "startMs": 6_900_000, "endMs": 7_150_000, "source": "frames",
              "endsAtMediaEnd": false, "hasContentAfter": true },
            // Un passage illisible est écarté seul, jamais toute la réponse.
            { "type": "Inconnu", "startMs": 1, "endMs": 2 },
        ],
    });
    mode.host.http.json(HttpMethod::Get, path, 200, &contract.to_string());
    let segments = load(&mode, "film");
    assert_eq!(segments["segments"].as_array().map(Vec::len), Some(1), "{segments}");
    assert_eq!(segments["segments"][0]["source"], "frames");
    assert_eq!(segments["analysisPending"], true);
    assert_eq!(segments["libraryId"], "bib-films");
    let asked = mode.host.http.last().expect("le serveur a été interrogé");
    assert_eq!(asked.url, format!("https://tentacle.test{path}"));
    assert_eq!(
        asked.header_value("Authorization"),
        Some(format!("Bearer {TEST_TOKEN}").as_str())
    );
    assert!(mode.sent().is_empty(), "rien ne passe par le proxy de Jellyfin");

    // Serveur d'avant (404), réponse étrangère, réseau : « rien », jamais un refus.
    mode.host.http.json(HttpMethod::Get, path, 404, "{}");
    assert_eq!(load(&mode, "film"), Value::Null);
    mode.host.http.json(
        HttpMethod::Get,
        path,
        200,
        r#"{"version":2,"itemId":"film","segments":[]}"#,
    );
    assert_eq!(load(&mode, "film"), Value::Null);
    assert_eq!(load(&mode, "jamais-pose"), Value::Null);
    assert!(mode.sent().is_empty());
}

#[test]
fn a_refusal_is_a_code_of_a_closed_list() {
    let ask = |host: &TestHost, item_id: &str| {
        host.ask(json!({ "domain": "playback", "type": "loadSegments", "itemId": item_id }))
    };
    for mode in both_modes() {
        for item_id in ["", "../Users", "a b", "film?x=1", &"a".repeat(65)] {
            let reply = ask(&mode.host, item_id);
            assert_eq!(
                reply,
                json!({ "status": "refused", "code": "invalid_item_id" }),
                "{}",
                mode.name
            );
        }
        assert!(mode.sent().is_empty(), "{}", mode.name);
    }
    let nobody = TestHost::new();
    assert_eq!(
        ask(&nobody, "film"),
        json!({ "status": "refused", "code": "no_session" })
    );
    assert!(nobody.http.requests().is_empty());
}
