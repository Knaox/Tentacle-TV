//! Les bandes-annonces en connexion DIRECTE (aucun serveur Tentacle), éprouvées
//! PAR LA PORTE : la fiche et l'aperçu servis par Jellyfin avec le jeton du
//! compte — mêmes intentions, même forme qu'avec un serveur.

use serde_json::{Value, json};

use crate::host::testing::{TEST_USER_ID, TestHost};
use crate::host::{HttpMethod, TransportError};

const FILM: &str = "0123456789abcdef0123456789abcdef";
const SERIES: &str = "11111111111111111111111111111111";
const EPISODE: &str = "22222222222222222222222222222222";
const SEASON_2: &str = "33333333333333333333333333333333";
const TRAILER: &str = "fedcba9876543210fedcba9876543210";
const TEASER: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SEASON_TRAILER: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn item(host: &TestHost, id: &str, body: Value) {
    let path = format!("/Users/{TEST_USER_ID}/Items/{id}");
    host.http.json(HttpMethod::Get, &path, 200, &body.to_string());
}

fn local_trailers(host: &TestHost, id: &str, body: Value) {
    let path = format!("/Users/{TEST_USER_ID}/Items/{id}/LocalTrailers");
    host.http.json(HttpMethod::Get, &path, 200, &body.to_string());
}

fn fiche(host: &TestHost, id: &str) -> Value {
    host.ask(json!({
        "domain": "discovery", "type": "ficheTrailers", "itemId": id, "lang": "fr-FR",
        "playable": ["local", "youtube", "dailymotion"],
    }))
}

fn preview(host: &TestHost, id: &str) -> Value {
    host.ask(json!({ "domain": "discovery", "type": "trailerPreview", "itemId": id, "lang": "fr-FR" }))
}

/// Un film qui a deux bandes-annonces locales et deux adresses YouTube.
fn film_host() -> TestHost {
    let host = TestHost::with_direct_session();
    item(
        &host,
        FILM,
        json!({
            "Id": FILM, "Type": "Movie", "Name": "Le Film", "LocalTrailerCount": 2,
            "RemoteTrailers": [
                { "Url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "Name": "Le Film - Bande Annonce [VF]" },
            ],
        }),
    );
    local_trailers(
        &host,
        FILM,
        json!([{ "Id": TEASER, "Name": "Teaser" }, { "Id": TRAILER, "Name": "Le Film-trailer" }]),
    );
    host
}

#[test]
fn a_film_shows_the_trailers_jellyfin_knows_the_real_trailer_first() {
    let host = film_host();
    let reply = fiche(&host, FILM);
    assert_eq!(reply["status"], "ok", "{reply}");
    let data = &reply["data"];
    assert_eq!(data["catalog"], true);
    assert_eq!(data["complete"], true);
    assert_eq!(data["language"], "fr");
    // Les locales en tête, la bande-annonce avant le teaser.
    let kinds: Vec<(&str, &str)> = data["entries"]
        .as_array()
        .expect("des entrées")
        .iter()
        .map(|entry| {
            (
                entry["type"].as_str().unwrap_or(""),
                entry["source"].as_str().unwrap_or(""),
            )
        })
        .collect();
    assert_eq!(kinds[..2], [("trailer", "local"), ("teaser", "local")]);
    assert_eq!(data["target"], json!({ "kind": "local", "itemId": TRAILER }));
    assert_eq!(data["entries"][0]["scope"], json!({ "kind": "movie" }));
    // Rien n'est demandé à un serveur Tentacle, et le titre est lu au nom du compte.
    assert!(host.http.urls().iter().all(|url| !url.contains("/api/")));
    assert!(host.http.urls().iter().any(|url| url.contains("Fields=RemoteTrailers")));
}

#[test]
fn the_preview_plays_what_the_button_would_and_the_title_is_read_once() {
    let host = film_host();
    let reply = preview(&host, FILM);
    assert_eq!(reply["data"]["status"], "found", "{reply}");
    let url = reply["data"]["stream"]["url"].as_str().unwrap_or_default();
    assert!(
        url.contains(&format!("/Videos/{TRAILER}/stream?Static=true&ApiKey=")),
        "{url}"
    );
    assert_eq!(reply["data"]["stream"]["hls"], false);
    // La fiche ouverte ensuite relit la mémoire, pas Jellyfin (dix minutes).
    let before = host.http.requests().len();
    assert_eq!(fiche(&host, FILM)["data"]["target"]["itemId"], TRAILER);
    assert_eq!(host.http.requests().len(), before);
    host.advance(601_000);
    fiche(&host, FILM);
    assert!(host.http.requests().len() > before);
}

/// Une série : sa bande-annonce, et celle de sa saison 2.
fn series_host() -> TestHost {
    let host = TestHost::with_direct_session();
    item(
        &host,
        EPISODE,
        json!({ "Id": EPISODE, "Type": "Episode", "SeriesId": SERIES, "ParentIndexNumber": 2, "IndexNumber": 5 }),
    );
    item(
        &host,
        SERIES,
        json!({ "Id": SERIES, "Type": "Series", "Name": "La Série", "LocalTrailerCount": 1 }),
    );
    host.http.json(
        HttpMethod::Get,
        &format!("/Shows/{SERIES}/Seasons"),
        200,
        &json!({ "Items": [
            { "Id": "44444444444444444444444444444444", "IndexNumber": 1, "LocalTrailerCount": 0 },
            { "Id": SEASON_2, "IndexNumber": 2, "LocalTrailerCount": 1 },
        ] })
        .to_string(),
    );
    local_trailers(&host, SERIES, json!([{ "Id": TRAILER, "Name": "La Série" }]));
    local_trailers(&host, SEASON_2, json!([{ "Id": SEASON_TRAILER, "Name": "Saison 2" }]));
    host
}

#[test]
fn an_episode_gets_the_trailer_of_its_season_then_of_its_series() {
    let host = series_host();
    let reply = fiche(&host, EPISODE);
    assert_eq!(reply["status"], "ok", "{reply}");
    let ids: Vec<&str> = reply["data"]["entries"]
        .as_array()
        .expect("des entrées")
        .iter()
        .filter_map(|entry| entry["playback"]["itemId"].as_str())
        .collect();
    assert_eq!(ids, [SEASON_TRAILER, TRAILER]);
    assert_eq!(
        reply["data"]["entries"][0]["scope"],
        json!({ "kind": "season", "season": 2 })
    );
    assert_eq!(reply["data"]["target"]["itemId"], SEASON_TRAILER);
    // L'aperçu d'une carte d'épisode : la même vidéo.
    let url = preview(&host, EPISODE)["data"]["stream"]["url"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(url.contains(&format!("/Videos/{SEASON_TRAILER}/stream")), "{url}");
    // La fiche de la série : la sienne d'abord, puis ses saisons.
    let series = fiche(&host, SERIES);
    assert_eq!(series["data"]["target"]["itemId"], TRAILER, "{series}");
}

#[test]
fn nothing_to_show_is_said_and_a_silent_jellyfin_is_asked_again() {
    // Un titre sans bande-annonce : rien, pour longtemps.
    let bare = TestHost::with_direct_session();
    item(&bare, FILM, json!({ "Id": FILM, "Type": "Movie", "Name": "Le Film" }));
    let reply = fiche(&bare, FILM);
    assert_eq!(reply["data"]["catalog"], true, "{reply}");
    assert_eq!(reply["data"]["target"], Value::Null);
    let miss = preview(&bare, FILM);
    assert_eq!(miss["data"]["reason"], "noTrailer", "{miss}");
    assert_eq!(miss["data"]["retryInMs"], Value::Null);

    // Un titre que ce compte ne voit pas (404) : rien non plus, sans erreur.
    let hidden = TestHost::with_direct_session();
    let path = format!("/Users/{TEST_USER_ID}/Items/{FILM}");
    hidden.http.json(HttpMethod::Get, &path, 404, "");
    local_trailers(&hidden, FILM, json!([]));
    assert_eq!(fiche(&hidden, FILM)["data"]["complete"], true);

    // Jellyfin muet : passager — la fiche le dit incomplet, la carte redemande, rien n'est retenu.
    let down = TestHost::with_direct_session();
    down.http.fail(HttpMethod::Get, &path, TransportError::Unreachable);
    local_trailers(&down, FILM, json!([]));
    let reply = fiche(&down, FILM);
    assert_eq!(reply["data"]["complete"], false, "{reply}");
    let miss = preview(&down, FILM);
    assert_eq!(miss["data"]["reason"], "failed", "{miss}");
    assert!(miss["data"]["retryInMs"].as_f64().is_some_and(|ms| ms > 0.0));
    item(
        &down,
        FILM,
        json!({ "Id": FILM, "Type": "Movie", "LocalTrailerCount": 1 }),
    );
    local_trailers(&down, FILM, json!([{ "Id": TRAILER, "Name": "" }]));
    assert_eq!(preview(&down, FILM)["data"]["status"], "found");
}

#[test]
fn another_kind_of_title_keeps_its_library_trailer_as_before() {
    // Ni film ni série (une vidéo personnelle) : pas de catalogue, mais sa locale garde son bouton.
    let host = TestHost::with_direct_session();
    item(
        &host,
        FILM,
        json!({ "Id": FILM, "Type": "Video", "LocalTrailerCount": 1 }),
    );
    local_trailers(&host, FILM, json!([{ "Id": TRAILER }]));
    let reply = fiche(&host, FILM);
    assert_eq!(reply["data"]["entries"], json!([]), "{reply}");
    assert_eq!(reply["data"]["target"], json!({ "kind": "local", "itemId": TRAILER }));
}
