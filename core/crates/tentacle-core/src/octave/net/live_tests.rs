//! Le RELEVÉ d'Octave en direct, rejoué hors ligne : les 82 échanges notés sur
//! un vrai Jellyfin (`core/contract/jellyfin/music_live_*.json`, voir
//! `live_scenario.rs`) sont reposés sur le réseau de doublure ; le cœur doit
//! refaire exactement les mêmes requêtes et en tirer les mêmes réponses.

use std::path::PathBuf;

use serde_json::{Value, json};

use super::live_scenario::{Told, scenario};
use crate::host::testing::{TestHost, path_and_query};

/// Les échanges relevés, dans l'ordre où le cœur les a faits.
fn recorded() -> Vec<String> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contract/jellyfin");
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with("music_live_"))
        .collect();
    files.sort();
    files
}

fn by_label<'a>(told: &'a Told, label: &str) -> &'a Value {
    told.iter()
        .find(|(name, _)| *name == label)
        .map(|(_, reply)| reply)
        .unwrap_or_else(|| panic!("pas de réponse « {label} »"))
}

#[test]
fn the_exchanges_recorded_on_a_real_jellyfin_replay_offline_request_for_request() {
    let files = recorded();
    assert_eq!(files.len(), 82, "le relevé a changé de taille : le refaire en entier");
    let host = TestHost::with_direct_session();
    let before = host.http.requests().len();
    let mut expected = Vec::new();
    for file in &files {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../contract/jellyfin")
            .join(file);
        let noted: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        host.http.replay(&format!("jellyfin/{file}"));
        expected.push((
            noted["method"].as_str().unwrap().to_owned(),
            noted["path"].as_str().unwrap().to_owned(),
            noted["sent"].clone(),
        ));
    }
    let told = scenario(&host, &|_| {});

    // Le cœur refait, hors ligne, exactement les requêtes que le vrai Jellyfin a servies : mêmes chemins, mêmes corps.
    let sent: Vec<(String, String, Value)> = host.http.requests()[before..]
        .iter()
        .map(|request| {
            let body = request
                .body
                .as_deref()
                .and_then(|body| serde_json::from_slice(body).ok())
                .unwrap_or(Value::Null);
            (
                format!("{:?}", request.method).to_uppercase(),
                path_and_query(&request.url).to_owned(),
                body,
            )
        })
        .collect();
    for (index, (got, wanted)) in sent.iter().zip(&expected).enumerate() {
        assert_eq!(got, wanted, "échange n° {}", index + 1);
    }
    assert_eq!(sent.len(), expected.len());

    // … et en tire ce qu'il en tirait en direct.
    let data = |label: &str| by_label(&told, label)["data"].clone();
    let names = |value: &Value, key: &str| -> Vec<String> {
        value
            .as_array()
            .into_iter()
            .flatten()
            .map(|item| item[key].as_str().unwrap_or("?").to_owned())
            .collect()
    };
    let entries = |label: &str| -> Vec<String> {
        data(label)["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|entry| entry["track"]["title"].as_str().unwrap_or("?").to_owned())
            .collect()
    };
    let status = data("status");
    assert_eq!(
        (
            status["available"].clone(),
            status["trackCount"].clone(),
            status["provider"].clone()
        ),
        (json!(true), json!(10), json!("jellyfin"))
    );
    assert_eq!(
        names(&data("albums-1")["items"], "title"),
        ["Album Alpha", "Album Bêta", "Album Gamma"]
    );
    assert_eq!(
        (data("albums-1")["total"].clone(), data("albums-1")["cursor"].clone()),
        (json!(4), json!("3"))
    );
    assert_eq!(
        (
            names(&data("albums-2")["items"], "title"),
            data("albums-2")["cursor"].clone()
        ),
        (vec!["Divers".to_owned()], Value::Null)
    );
    let album = data("album");
    assert_eq!(
        (
            album["title"].as_str(),
            album["year"].as_i64(),
            album["favorite"].as_bool()
        ),
        (Some("Album Alpha"), Some(2021), Some(false))
    );
    assert_eq!(names(&album["tracks"], "title"), ["Aube", "Brume", "Crête"]);
    assert_eq!(album["tracks"][0]["format"]["codec"], "flac");
    assert_eq!(
        names(&data("artists")["items"], "name"),
        ["Artiste Deux", "Artiste Trois", "Artiste Un"]
    );
    assert_eq!(by_label(&told, "album-absent")["code"], "octave_not_found");
    // Les favoris, par le jeton du compte.
    assert_eq!(names(&data("liked")["items"], "title"), ["Brume"]);
    assert_eq!(data("album-liked")["favorite"], true);
    assert_eq!(data("liked-empty")["total"], 0);
    // Une playlist, de sa création à sa suppression.
    assert_eq!(
        (
            data("playlist-create")["name"].as_str(),
            data("playlist-create")["editable"].as_bool()
        ),
        (Some("Banc du cœur"), Some(true))
    );
    assert_eq!(entries("playlist-create"), ["Aube", "Brume"]);
    assert_eq!(entries("playlist-insert"), ["Crête", "Aube", "Brume"]);
    assert_eq!(entries("playlist-move"), ["Aube", "Brume", "Crête"]);
    assert_eq!(entries("playlist-remove"), ["Brume", "Crête"]);
    assert_eq!(entries("playlist-renamed"), ["Crête", "Brume"]);
    assert_eq!(data("playlist-renamed")["name"], "Banc renommé");
    assert_eq!(
        (
            data("playlists").as_array().map(Vec::len),
            data("playlists-empty").as_array().map(Vec::len)
        ),
        (Some(1), Some(0))
    );
    // La source d'un titre, et un rapport d'écoute accepté.
    let source = data("source");
    assert_eq!(
        (
            source["origin"].as_str(),
            source["durationMs"].as_i64(),
            source["format"]["lossless"].as_bool()
        ),
        (Some("library"), Some(2_000), Some(true))
    );
    assert!(
        source["url"]
            .as_str()
            .is_some_and(|url| url.starts_with("/Audio/") && url.ends_with("/stream?static=true")),
        "{source}"
    );
    assert_eq!(data("report-stop"), json!({ "ok": true }));
    // L'accueil dit ce qui vient d'être écouté ; la recherche est celle de Jellyfin, les playlists par leur nom.
    let home = data("home");
    assert_eq!(names(&home["recentlyPlayed"], "title"), ["Aube"]);
    assert_eq!(names(&home["mostPlayed"], "title"), ["Aube"]);
    assert_eq!(names(&home["recentlyAdded"], "title").len(), 4);
    assert_eq!(
        (home["playlists"].as_array().map(Vec::len), home.get("forYou")),
        (Some(0), None)
    );
    assert_eq!(names(&data("search")["albums"], "title"), ["Album Alpha", "Album Bêta"]);
    assert_eq!(names(&data("search-track")["tracks"], "title"), ["Brume"]);
    assert_eq!(names(&data("search-playlist")["playlists"], "name"), ["Banc du cœur"]);
    let blank = data("search-blank");
    assert_eq!(
        (blank["query"].as_str(), blank["tracks"].as_array().map(Vec::len)),
        (Some(" ?! "), Some(0))
    );
}
