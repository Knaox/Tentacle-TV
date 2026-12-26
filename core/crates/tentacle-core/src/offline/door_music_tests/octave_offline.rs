//! OCTAVE HORS LIGNE par la porte (vague 4J, J-7) : la musique gardée répond aux questions d'Octave
//! d'en ligne — playlists, playlist, album, accueil, recherche —, avec les pochettes posées par le
//! moteur ; rien ne part au réseau, le reste est refusé aussitôt.

use serde_json::{Value, json};

use super::kit::{Bench, FREE, transfer};
use crate::host::HttpResponse;
use crate::host::testing::FakeAnswer;

const JPEG: &[u8] = &[0xff, 0xd8, 0xff, 0xe0, 1, 2, 3];
const P1: &str = "0000000000000000000000000000aaaa";

fn id(n: u8) -> String {
    format!("{n:032x}")
}

/// Un titre de la bibliothèque, sa fiche comme l'interface la montrait (pochette du serveur).
fn item(n: u8, title: &str, album: &str) -> Value {
    let id = id(n);
    let track = json!({ "key": format!("jf:{id}"), "jellyfinId": id, "title": title,
        "artists": [{ "name": "Artiste", "jellyfinId": "ar1" }],
        "album": { "title": album, "jellyfinId": format!("al{album}") },
        "durationMs": 20_000, "artworkUrl": format!("/api/music/artwork/{id}?tag=t") });
    json!({
        "trackKey": format!("jf:{id}"), "origin": "library",
        "sourcePath": format!("/api/downloads/original/{id}?mediaSourceId={id}"),
        "variant": "original", "preset": null, "containerExt": "flac", "expectedSize": 3, "estimatedSize": null,
        "title": title, "artist": "Artiste", "album": album, "albumKey": format!("jf:al{album}"),
        "discNumber": 1, "trackNumber": n, "durationMs": 20_000,
        "artworkPath": format!("/api/music/artwork/{id}?tag=t"), "trackJson": track.to_string(),
    })
}

fn keep(bench: &Bench, items: Value, collection: Value) {
    let outcome = bench.ask(
        "musicEnqueue",
        json!({ "items": items, "freeBytes": FREE, "collection": collection }),
    );
    assert_eq!(outcome["accepted"], true, "{outcome}");
    // Le pilote va au bout de chaque titre (deux à la fois au plus) : chaque fin en lance un autre.
    let mut events = bench.events();
    while let Some(event) = events.iter().find(|event| event["type"] == "transfer").cloned() {
        events.retain(|known| known != &event);
        let (file, request) = transfer(std::slice::from_ref(&event));
        events.extend(bench.deliver(file, &request, b"abc"));
    }
}

fn music(bench: &Bench, call: Value) -> Value {
    let mut intent = call;
    intent["domain"] = json!("octave");
    intent["type"] = json!("music");
    bench.host.ask(intent)
}

fn ok(reply: Value) -> Value {
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

/// Deux titres d'une playlist gardée, un titre gardé seul ; leurs pochettes posées par le moteur.
fn kept_bench() -> Bench {
    let bench = kept_online();
    bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    bench
}

fn kept_online() -> Bench {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.host.http.handle(|request| {
        request.url.contains("/api/music/artwork/").then(|| -> FakeAnswer {
            Ok(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: JPEG.to_vec(),
            })
        })
    });
    let playlist = json!({ "key": format!("playlist:jf:{P1}"), "kind": "playlist", "title": "Route",
        "subtitle": null, "coverItemId": null, "trackKeys": [format!("jf:{}", id(1)), format!("jf:{}", id(2)), "jf:absent"] });
    keep(
        &bench,
        json!([item(1, "Atlantique", "Mer"), item(2, "Brume", "Ciel")]),
        playlist,
    );
    let single = json!({ "key": format!("track:jf:{}", id(3)), "kind": "track", "title": "Écume",
        "subtitle": null, "coverItemId": null, "trackKeys": [format!("jf:{}", id(3))] });
    keep(&bench, json!([item(3, "Écume", "Mer")]), single);
    // Le « Garder » a lancé la prise des pochettes ; une passe de plus n'a donc rien à poser.
    let context = bench.host.context();
    let still_missing = bench
        .host
        .block_on(async move { crate::offline::music_covers::complete_missing(&context).await });
    assert_eq!(still_missing, 0, "les pochettes sont parties avec les titres");
    let context = bench.host.context();
    let posed = crate::offline::runtime::local::with_base(&context, |opened| {
        opened
            .engine
            .db()
            .query_row(
                "SELECT COUNT(*) FROM music_meta WHERE cover_rel IS NOT NULL",
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|_| crate::door::Refusal("offline_store"))
    });
    assert_eq!(posed, Ok(3), "une pochette par titre gardé");
    bench
}

#[test]
fn hors_ligne_les_playlists_sont_celles_gardees_avec_leurs_pochettes_locales() {
    let bench = kept_bench();
    let before = bench.host.http.requests().len();
    let playlists = ok(music(&bench, json!({ "call": "playlists" })));
    assert_eq!(playlists.as_array().map(Vec::len), Some(1), "{playlists}");
    let route = &playlists[0];
    assert_eq!(
        (&route["jellyfinId"], &route["name"], &route["trackCount"]),
        (&json!(P1), &json!("Route"), &json!(2))
    );
    assert_eq!(route["editable"], false, "rien ne s'écrit sans réseau");
    let cover = route["artworkUrl"].as_str().expect("une pochette");
    assert!(
        cover.starts_with("file:///racine/media/") && cover.ends_with("/cover.jpg"),
        "{cover}"
    );

    let detail = ok(music(&bench, json!({ "call": "playlist", "id": P1 })));
    let titles: Vec<&str> = detail["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["track"]["title"].as_str())
        .collect();
    assert_eq!(
        titles,
        ["Atlantique", "Brume"],
        "l'ordre de la playlist, ses titres gardés seulement"
    );
    assert!(
        detail["entries"][0]["track"]["artworkUrl"]
            .as_str()
            .is_some_and(|url| url.starts_with("file://"))
    );
    assert_eq!(bench.host.http.requests().len(), before, "hors ligne, RIEN ne part");
}

#[test]
fn hors_ligne_l_accueil_ne_montre_que_ce_qui_est_garde() {
    let bench = kept_bench();
    let home = ok(music(&bench, json!({ "call": "home" })));
    assert_eq!(home["recentlyAdded"], json!([]), "pas de catalogue");
    assert_eq!(home["mostPlayed"], json!([]));
    assert_eq!(home["forYou"], Value::Null, "pas de recommandation");
    assert_eq!(home["playlists"].as_array().map(Vec::len), Some(1));
    let singles: Vec<&str> = home["keptTracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["title"].as_str())
        .collect();
    assert_eq!(singles, ["Écume"], "les titres gardés SEULS");
}

#[test]
fn hors_ligne_la_recherche_cherche_dans_ce_qui_est_garde_sans_accents() {
    let bench = kept_bench();
    let found = ok(music(&bench, json!({ "call": "search", "q": "ECUME", "limit": 20 })));
    let titles: Vec<&str> = found["tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["title"].as_str())
        .collect();
    assert_eq!(titles, ["Écume"]);
    let by_list = ok(music(&bench, json!({ "call": "search", "q": "rou", "limit": 20 })));
    assert_eq!(by_list["playlists"][0]["name"], "Route");
    assert_eq!(by_list["artists"], json!([]));
}

#[test]
fn hors_ligne_le_catalogue_est_refuse_aussitot() {
    let bench = kept_bench();
    for call in [
        json!({ "call": "liked" }),
        json!({ "call": "albums" }),
        json!({ "call": "status" }),
        json!({ "call": "playlist", "id": "ffffffffffffffffffffffffffffffff" }),
    ] {
        let reply = music(&bench, call.clone());
        assert_eq!(reply["status"], "refused", "{call} : {reply}");
    }
    assert_eq!(music(&bench, json!({ "call": "liked" }))["code"], "unreachable");
}

#[test]
fn en_ligne_la_musique_gardee_ne_repond_pas_a_la_place_du_serveur() {
    // En ligne, la question part au fournisseur de la session (ici un serveur sans `music.library` :
    // son refus à lui), jamais à la musique gardée.
    let bench = kept_online();
    let reply = music(&bench, json!({ "call": "playlists" }));
    assert_eq!(reply["code"], "octave_not_available", "{reply}");
}

#[test]
fn hors_ligne_un_album_garde_s_ouvre_et_se_montre_a_l_accueil() {
    let bench = kept_online();
    let album = json!({ "key": "album:jf:almer", "kind": "album", "title": "Mer", "subtitle": "Artiste",
        "coverItemId": null, "trackKeys": [format!("jf:{}", id(4)), format!("jf:{}", id(5))] });
    keep(
        &bench,
        json!([item(4, "Houle", "Mer"), item(5, "Lagune", "Mer")]),
        album,
    );
    bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    let shown = ok(music(&bench, json!({ "call": "album", "id": "almer" })));
    assert_eq!(
        (&shown["title"], &shown["trackCount"]),
        (&json!("Mer"), &json!(2)),
        "{shown}"
    );
    let titles: Vec<&str> = shown["tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["title"].as_str())
        .collect();
    assert_eq!(titles, ["Houle", "Lagune"]);
    let home = ok(music(&bench, json!({ "call": "home" })));
    assert_eq!(home["keptAlbums"][0]["title"], "Mer");
}
