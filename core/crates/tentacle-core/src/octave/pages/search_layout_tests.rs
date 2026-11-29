//! La mise en page d'une recherche : les cas de `searchLayout.test.ts`, puis la parité avec le TypeScript
//! (`searchLayout.parity.test.ts`) — cas communs `core/parity/octave/search-layout.cases.json`, rejoués par la PORTE
//! (`octave.page` › `searchLayout`).

use serde_json::{Value, json};

use super::search_layout::{SIDE_TRACKS, layout_search};
use crate::host::testing::TestHost;
use crate::parity;

fn track(key: &str, title: &str, artist: &str, duration_ms: Option<u32>, library: bool) -> Value {
    json!({ "key": key, "jellyfinId": if library { json!(key) } else { Value::Null },
        "title": title, "artists": [{ "name": artist, "mbid": null }], "album": null, "durationMs": duration_ms,
        "mbids": { "recording": null } })
}

fn album(key: &str, title: &str, artist: &str) -> Value {
    json!({ "key": key, "title": title, "artists": [{ "name": artist, "mbid": null }], "kind": "album",
        "mbids": { "release": null, "releaseGroup": null } })
}

fn artist(key: &str, name: &str) -> Value {
    json!({ "key": key, "name": name, "mbid": null })
}

fn keys(list: &Value) -> Vec<&str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["key"].as_str())
        .collect()
}

#[test]
fn le_meilleur_resultat_remplace_par_son_jumeau_ouvre_les_titres_une_seule_fois() {
    let mine = track("jf:1", "Thunder", "Imagine Dragons", Some(187_000), true);
    let theirs = track("ext:x", "Thunder", "Imagine Dragons", Some(187_000), false);
    let other = track("ext:2", "Thunderstruck", "AC/DC", None, false);
    let layout = layout_search(
        &json!({ "tracks": [mine] }),
        &json!({ "top": { "kind": "track", "track": theirs }, "tracks": [theirs, other] }),
    );
    assert_eq!(layout["top"], json!({ "kind": "track", "track": mine }));
    assert_eq!(keys(&layout["tracks"]), ["jf:1", "ext:2"]);
    assert_eq!(keys(&layout["sideTracks"]), ["jf:1", "ext:2"]);
}

#[test]
fn un_artiste_en_tete_ses_titres_d_abord_et_il_n_est_pas_repete() {
    let top = json!({ "kind": "artist", "artist": artist("ext:ar", "Kenshi Yonezu"),
        "tracks": [track("ext:t1", "Lemon", "Kenshi Yonezu", None, false), track("ext:t2", "IRIS OUT", "Kenshi Yonezu", None, false)] });
    let layout = layout_search(
        &json!({ "tracks": [track("jf:9", "KICK BACK", "Kenshi Yonezu", None, true)] }),
        &json!({ "top": top, "tracks": [track("ext:t3", "Flamingo", "Kenshi Yonezu", None, false)],
            "artists": [artist("ext:ar", "Kenshi Yonezu"), artist("ext:u", "Utada")] }),
    );
    assert_eq!(layout["top"]["kind"], "artist");
    assert_eq!(keys(&layout["sideTracks"]), ["ext:t1", "ext:t2", "jf:9", "ext:t3"]);
    assert_eq!(keys(&layout["tracks"]), ["jf:9", "ext:t3"]);
    assert_eq!(keys(&layout["artists"]), ["ext:u"]);
}

#[test]
fn un_album_en_tete_cede_a_son_jumeau_et_quitte_les_albums() {
    let theirs = album("ext:al", "Evolve", "Imagine Dragons");
    let own = album("jf:al", "Evolve", "Imagine Dragons");
    let layout = layout_search(
        &json!({ "albums": [own] }),
        &json!({ "top": { "kind": "album", "album": theirs }, "albums": [theirs, album("ext:al2", "Origins", "Imagine Dragons")] }),
    );
    assert_eq!(layout["top"], json!({ "kind": "album", "album": own }));
    assert_eq!(keys(&layout["albums"]), ["ext:al2"]);
}

#[test]
fn six_titres_au_plus_a_cote_et_une_page_vide_reconnue() {
    let many: Vec<Value> = (0..10)
        .map(|i| track(&format!("ext:{i}"), &format!("T{i}"), "A", None, false))
        .collect();
    let playlist = json!({ "key": "ext:p", "title": "p" });
    let layout = layout_search(
        &Value::Null,
        &json!({ "tracks": many, "playlists": [playlist, playlist] }),
    );
    assert_eq!(layout["sideTracks"].as_array().map(Vec::len), Some(SIDE_TRACKS));
    assert_eq!(layout["tracks"].as_array().map(Vec::len), Some(10));
    assert_eq!(layout["externalPlaylists"].as_array().map(Vec::len), Some(1));
    assert_eq!(layout["empty"], false);
    assert_eq!(layout_search(&json!({ "tracks": [] }), &json!({}))["empty"], true);
    assert_eq!(layout_search(&Value::Null, &Value::Null)["empty"], true);
}

#[test]
fn la_mise_en_page_rend_ce_que_rend_le_typescript() {
    let host = TestHost::new();
    let cases = parity::load::<Value, Value>("octave/search-layout.cases.json");
    assert!(cases.len() >= 50, "trop peu de cas : {}", cases.len());
    for case in cases {
        let ask = json!({ "domain": "octave", "type": "page", "op": "searchLayout",
            "library": case.input["library"], "external": case.input["external"] });
        let told = host.ask(ask)["data"]["searchLayout"].clone();
        assert_eq!(told, case.expected, "« {} »", case.name);
    }
}
