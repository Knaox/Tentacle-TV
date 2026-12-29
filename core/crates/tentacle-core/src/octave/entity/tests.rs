//! Les pages d'Octave, composées par le moteur.

use serde_json::{Value, json};

use super::album::{in_disc_order, notes};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;
use crate::octave::rows::tests::{album, library, octave, track};
use crate::parity;

fn page(host: &TestHost, kind: &str, id: &str, lang: &str) -> Value {
    let told = host.ask(json!({ "domain": "octave", "type": "entityView", "kind": kind, "id": id, "lang": lang }));
    assert_eq!(told["status"], "ok", "{told}");
    told["data"].clone()
}

fn library_host() -> TestHost {
    let host = TestHost::with_server_session();
    octave(&host, &["music.library", "music.libraryMatch"]);
    host
}

#[test]
fn an_album_comes_disc_by_disc_with_its_date_its_length_and_its_notes() {
    let host = library_host();
    let mut own = album("jf:al");
    own["tracks"] = json!([
        track("jf:c", json!({ "discNumber": 2, "trackNumber": 1 })),
        track("jf:b", json!({ "discNumber": 1, "trackNumber": 2 })),
        track("jf:a", json!({ "discNumber": 1, "trackNumber": 1 })),
    ]);
    own["artists"] =
        json!([{ "name": "Air", "jellyfinId": null, "external": null }, { "name": "Beck", "jellyfinId": "be" }]);
    own["releaseDate"] = json!("2001-05-14T00:00:00Z");
    own["trackCount"] = json!(3);
    own["durationMs"] = json!(4_320_000);
    own["description"] = json!("Source : https://exemple.org/a.\n\n  Licence libre  ");
    host.http
        .json(HttpMethod::Get, "/api/music/albums/al", 200, &own.to_string());
    let told = page(&host, "album", "al", "fr");
    let keys: Vec<&str> = told["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|track| track["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["jf:a", "jf:b", "jf:c"]);
    assert_eq!(told["discs"], json!([{ "disc": 1, "at": 0 }, { "disc": 2, "at": 2 }]));
    assert_eq!(told["released"], "14 mai 2001");
    assert_eq!(told["year"], "2001");
    assert_eq!(told["length"], json!({ "hours": 1, "minutes": 12 }));
    assert_eq!(
        (&told["byline"], &told["artistTarget"]),
        (&json!("Air, Beck"), &json!("be"))
    );
    assert_eq!(told["owned"], 0, "un album de la bibliothèque est à elle en entier");
    assert_eq!(told["contextId"], "album:al");
    assert_eq!(
        told["notes"],
        json!([
            [{ "text": "Source : ", "url": null }, { "text": "https://exemple.org/a", "url": "https://exemple.org/a" }, { "text": ".", "url": null }],
            [{ "text": "Licence libre", "url": null }],
        ])
    );
    assert!(
        told["item"].get("tracks").is_none(),
        "les titres ne sont dits qu'une fois"
    );
}

#[test]
fn one_disc_is_not_announced_and_a_partial_date_is_not_a_date() {
    let tracks = in_disc_order(vec![json!({ "key": "b" }), json!({ "key": "a", "trackNumber": 0 })]);
    assert_eq!(tracks[0]["key"], "b", "à égalité, l'ordre reçu");
    let host = library_host();
    let mut own = album("jf:al");
    own["tracks"] = json!([track("jf:a", json!({}))]);
    own["releaseDate"] = json!("2001-05");
    host.http
        .json(HttpMethod::Get, "/api/music/albums/al", 200, &own.to_string());
    let told = page(&host, "album", "al", "en");
    assert_eq!((&told["discs"], &told["released"]), (&json!([]), &Value::Null));
    assert_eq!(told["length"], json!({ "hours": 0, "minutes": 0 }));
    assert_eq!(notes(None).len(), 0);
}

#[test]
fn an_album_from_elsewhere_says_what_the_library_has_and_where_to_go() {
    let host = library_host();
    library(&host);
    let mut outside = album("ext:demo:al");
    outside["tracks"] = json!([track("ext:demo:a", json!({})), track("ext:demo:b", json!({}))]);
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/album/al", 200, &outside.to_string());
    let told = page(&host, "album", "ext:demo:al", "fr");
    assert_eq!((&told["libraryAlbum"], &told["owned"]), (&json!("al"), &json!(1)));
    assert_eq!(told["tracks"][0]["key"], "jf:a");
    // Une autre extension l'a donnée : personne ne la sert ici, sans une erreur.
    assert_eq!(page(&host, "album", "ext:autre:al", "fr"), Value::Null);
}

#[test]
fn a_page_from_elsewhere_already_seen_opens_without_a_network() {
    let host = library_host();
    let mut outside = album("ext:demo:al");
    outside["tracks"] = json!([track("ext:demo:b", json!({}))]);
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/album/al", 200, &outside.to_string());
    let online = page(&host, "album", "ext:demo:al", "fr");
    host.ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    host.settle();
    // L'extension est oubliée avec le lancement ; une autre langue : la vue gardée ne répond pas, c'est la règle qui recompose.
    crate::octave::extension::provider::forget(&host.context());
    let told = page(&host, "album", "ext:demo:al", "en");
    assert_eq!(told["tracks"][0]["key"], online["tracks"][0]["key"]);
    assert_eq!(told["title"], online["title"]);
}

#[test]
fn an_artist_shows_ten_titles_and_its_releases_by_kind() {
    let host = library_host();
    let tops: Vec<Value> = (0..12).map(|at| track(&format!("jf:{at}"), json!({}))).collect();
    let release = |key: &str, kind: &str, date: &str| {
        let mut one = album(key);
        (one["kind"], one["releaseDate"]) = (json!(kind), json!(date));
        one["artworkUrl"] = json!(format!("/cover/{key}"));
        one
    };
    let artist = json!({ "key": "jf:ar", "jellyfinId": "ar", "external": null, "name": "Air", "imageUrl": null, "topTracks": tops,
        "albums": [release("jf:s", "single", "2020"), release("jf:old", "album", "1998-01-01"), release("jf:new", "album", "2012")] });
    host.http
        .json(HttpMethod::Get, "/api/music/artists/ar", 200, &artist.to_string());
    let told = page(&host, "artist", "ar", "fr");
    assert_eq!(told["tracks"].as_array().unwrap().len(), 10);
    assert_eq!((&told["folded"], &told["releaseCount"]), (&json!(5), &json!(3)));
    let shelves = &told["releases"];
    assert_eq!(
        (&shelves[0]["group"], &shelves[1]["group"]),
        (&json!("albums"), &json!("singles"))
    );
    assert_eq!(shelves[0]["albums"][0]["key"], "jf:new");
    // Sans portrait, la page prend les couleurs de sa première parution.
    assert_eq!(
        (&told["artworkUrl"], &told["face"]),
        (&Value::Null, &json!("/cover/jf:s"))
    );
}

#[test]
fn a_mix_opens_from_the_home_already_read() {
    let host = library_host();
    let covers = ["/1", "/1", "/2", "/3", "/4"];
    let tracks: Vec<Value> = covers
        .iter()
        .enumerate()
        .map(|(at, cover)| track(&format!("jf:{at}"), json!({ "artworkUrl": cover })))
        .collect();
    let home = json!({ "recentlyPlayed": [], "playlists": [], "forYou": { "mixes": [
        { "id": "artist:x", "kind": "artist", "artist": { "name": "Air" }, "artistNames": ["Air", "Beck", "Cake", "Doors"], "tracks": tracks },
        { "id": "favorites", "kind": "favorites", "artist": null, "artistNames": ["Air", "Beck"], "tracks": [] },
    ] } });
    host.http
        .json(HttpMethod::Get, "/api/music/home", 200, &home.to_string());
    let told = host.ask(json!({ "domain": "octave", "type": "musicRows", "call": "home" }));
    assert_eq!(told["status"], "ok");
    let mix = page(&host, "homeMix", "artist:x", "fr");
    assert_eq!(
        (&mix["mix"]["artist"], &mix["mix"]["subtitle"]),
        (&json!("Air"), &json!("Air, Beck, Cake"))
    );
    let covers = mix["mix"]["covers"].as_array().unwrap().iter();
    let urls: Vec<&str> = covers.map(|cover| cover["url"].as_str().unwrap()).collect();
    assert_eq!(urls, ["/1", "/2", "/3", "/4"]);
    assert_eq!(
        (&mix["contextId"], &mix["count"]),
        (&json!("home:mix:artist:x"), &json!(5))
    );
    let favorites = page(&host, "homeMix", "favorites", "en");
    assert_eq!(
        (&favorites["mix"]["artist"], &favorites["mix"]["subtitle"]),
        (&Value::Null, &json!("Air, Beck"))
    );
    assert_eq!(host.http.count(HttpMethod::Get, "/api/music/home"), 1);
    // Renouvelé depuis : introuvable, après l'avoir demandé.
    assert_eq!(page(&host, "homeMix", "artist:hier", "fr"), Value::Null);
}

#[test]
fn a_page_shown_joins_the_visits_without_its_titles_nor_its_looks() {
    let host = library_host();
    let item = json!({ "key": "jf:al", "jellyfinId": "al", "title": "Moon", "tracks": [1], "artwork": { "uri": "x" }, "libraryAlbumId": null });
    let told = host.ask(json!({ "domain": "octave", "type": "entityVisited", "kind": "album", "item": item }));
    assert_eq!(told["status"], "ok");
    let stored: Value = serde_json::from_str(&host.platform.item("tentacle_octave_recent_visits").unwrap()).unwrap();
    let (owner, kept) = stored.as_object().unwrap().iter().next().unwrap();
    assert!(owner.starts_with("https://tentacle.test|"), "{owner}");
    assert_eq!(
        kept["visits"][0]["item"],
        json!({ "key": "jf:al", "jellyfinId": "al", "title": "Moon" })
    );
}

#[test]
fn the_albums_seen_are_prepared_sparingly() {
    let host = library_host();
    let shown = |keys: &[&str]| -> Value {
        let albums: Vec<Value> = keys.iter().map(|key| album(key)).collect();
        host.ask(json!({ "domain": "octave", "type": "albumsShown", "albums": albums }))["data"].clone()
    };
    assert_eq!(shown(&["jf:a", "ext:demo:1", "ext:demo:2"]), json!(["ext:demo:1"]));
    assert_eq!(shown(&["ext:demo:1", "ext:demo:2"]), json!(["ext:demo:2"]));
    assert_eq!(shown(&["ext:demo:1", "ext:demo:2"]), json!([]));
    shown(&["ext:demo:3"]);
    shown(&["ext:demo:4"]);
    assert_eq!(shown(&["ext:demo:5"]), json!([]), "quatre par minute");
}

#[test]
fn the_notes_and_the_order_of_an_album_are_those_of_the_typescript() {
    for case in parity::load::<Option<String>, Value>("octave/album-notes.cases.json") {
        parity::assert_same_json(&notes(case.input.as_deref()), &case.expected, &case.name);
    }
    for case in parity::load::<Vec<Value>, Value>("octave/disc-order.cases.json") {
        let ordered = in_disc_order(case.input);
        let mut discs: Vec<f64> = ordered.iter().map(super::album::disc_of).collect();
        discs.dedup();
        let keys: Vec<&Value> = ordered.iter().map(|track| &track["key"]).collect();
        parity::assert_same_json(&json!({ "keys": keys, "discs": discs }), &case.expected, &case.name);
    }
}
