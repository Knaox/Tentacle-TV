//! Garder EN DIRECT de Jellyfin, par la porte : l'Original repris par plage,
//! l'Allégé pièce par pièce — et la liste des segments demandée par le CŒUR,
//! jamais par l'hôte.

use serde_json::json;

use super::kit::{Bench, cut, light, of_type, original, transfer, types};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_TOKEN, TestHost};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::light_index::remuxed_path;
use crate::offline::engine::light_index::tests::{fragmented, whole};

const ITEM: &str = "0123456789abcdef0123456789abcdef";
const LIGHT: &str = "/racine/media/0123456789abcdef0123456789abcdef/light-ms1-p720.mp4";
const PLAYLIST: &str = "#EXTM3U\n#EXT-X-PLAYLIST-TYPE:VOD\n#EXT-X-MAP:URI=\"hls1/main/-1.mp4?v=1\"\n#EXTINF:6.0, nodesc\nhls1/main/0.mp4?v=1\n#EXTINF:6.0, nodesc\nhls1/main/1.mp4?v=1\n#EXT-X-ENDLIST\n";

fn playlist_path() -> String {
    format!("/Videos/{ITEM}/main.m3u8")
}

/// La valeur d'un paramètre d'une adresse.
fn query_value<'a>(url: &'a str, name: &str) -> &'a str {
    let (_, query) = url.split_once('?').expect("une requête");
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or_else(|| panic!("{name} absent de {url}"))
}

/// Le jeton de l'utilisateur, dans l'en-tête que la session fabrique.
fn carries_the_user_token(authorization: &str) -> bool {
    authorization.starts_with("MediaBrowser Client=\"") && authorization.ends_with(&format!("Token=\"{TEST_TOKEN}\""))
}

#[test]
fn a_direct_original_comes_from_jellyfin_and_resumes_by_range() {
    let bench = Bench::direct();
    bench.open(json!({}));
    let file = bench.keep(original("film", 8));
    let (_, request) = transfer(&bench.events());
    // Jellyfin lui-même, avec le jeton de l'UTILISATEUR en en-tête — jamais dans l'adresse.
    assert_eq!(request["url"], "https://jellyfin.test/Items/film/Download");
    assert!(carries_the_user_token(
        request["headers"]["Authorization"].as_str().unwrap_or_default()
    ));
    assert_eq!(request["resumeFrom"], 0);
    bench.write(&request, b"film");
    bench.outcome(file, cut(4));
    assert_eq!(bench.state("film")["status"], "paused");
    // La relance part seule, 5 s plus tard, à l'octet où il en était.
    bench.host.advance(5_000);
    let (_, resumed) = transfer(&bench.events());
    assert_eq!(resumed["resumeFrom"], 4);
    let headers = resumed["headers"].as_object().expect("des en-têtes");
    assert!(
        headers.keys().all(|name| !name.eq_ignore_ascii_case("range")),
        "le pilote pose la plage"
    );
    bench.write(&resumed, b"film");
    bench.outcome(file, json!({ "kind": "done", "status": 206 }));
    let row = bench.state("film");
    assert_eq!((&row["status"], &row["bytesDone"]), (&json!("complete"), &json!(8)));
    assert_eq!(
        bench.files.text("/racine/media/film/original-ms1.mkv").as_deref(),
        Some("filmfilm")
    );

    // Jellyfin refuse lui-même un compte sans le droit : une erreur, pas une relance sans fin.
    let other = bench.keep(original("interdit", 4));
    bench.events();
    bench.outcome(other, json!({ "kind": "done", "status": 403 }));
    let refused = bench.state("interdit");
    assert_eq!(
        (&refused["status"], &refused["errorCode"]),
        (&json!("error"), &json!("unavailable"))
    );
}

#[test]
fn a_direct_light_file_is_taken_piece_by_piece_and_the_core_asks_for_the_playlist() {
    let bench = Bench::direct();
    bench.host.http.json(HttpMethod::Get, &playlist_path(), 200, PLAYLIST);
    bench.open(json!({ "finalizesLight": true }));
    bench.events();
    let file = bench.keep(light(ITEM));
    let events = bench.events();
    // Ni la liste ni l'arrêt du transcodage ne sont demandés à l'hôte…
    assert_eq!(types(&events), ["changed", "busy", "held", "transfer"]);
    // …le cœur a demandé la liste lui-même, au nom de l'utilisateur.
    let asked = bench.host.http.requests();
    let list = asked
        .iter()
        .find(|request| request.url.contains("/main.m3u8"))
        .expect("la liste");
    assert_eq!(list.method, HttpMethod::Get);
    let prefix = format!("https://jellyfin.test/Videos/{ITEM}/main.m3u8?segmentContainer=mp4&");
    assert!(list.url.starts_with(&prefix), "{}", list.url);
    assert!(!list.url.contains(TEST_TOKEN), "le jeton ne va jamais dans l'adresse");
    assert!(carries_the_user_token(
        list.header_value("Authorization").unwrap_or_default()
    ));
    // La session de transcodage vient de l'ALÉA de l'hôte : le tirage suivant d'un cœur jumeau.
    let session = query_value(&list.url, "playSessionId");
    assert_eq!(session, TestHost::with_direct_session().context().random.hex(16));
    assert_eq!(
        query_value(&list.url, "deviceId"),
        format!("tentacle-dl-{}", &session[..8])
    );

    // Les pièces partent une à une : initialisation, puis les segments.
    let (_, init) = transfer(&events);
    assert!(
        init["url"]
            .as_str()
            .is_some_and(|url| url.ends_with("/hls1/main/-1.mp4?v=1"))
    );
    assert!(
        init["partPath"]
            .as_str()
            .is_some_and(|path| path.ends_with("init.mp4.part"))
    );
    assert!(carries_the_user_token(
        init["headers"]["Authorization"].as_str().unwrap_or_default()
    ));
    let start = fragmented();
    let (_, first) = transfer(&bench.deliver(file, &init, &start));
    assert!(
        first["url"]
            .as_str()
            .is_some_and(|url| url.ends_with("/hls1/main/0.mp4?v=1"))
    );
    let after_first = bench.deliver(file, &first, b"[seg0]");
    // La progression est celle du FICHIER, pas de la pièce.
    let progress = of_type(&after_first, "progress");
    assert_eq!(progress[0]["bytesDone"], start.len() + 6);
    let (_, second) = transfer(&after_first);
    let finished = bench.deliver(file, &second, b"[seg1]");

    // Tout est là : assemblé, puis remis au remux natif de la plateforme.
    let whole_film = [start.as_slice(), b"[seg0][seg1]"].concat();
    assert_eq!(bench.files.read_bytes(LIGHT).as_deref(), Ok(whole_film.as_slice()));
    let finalize = of_type(&finished, "finalize");
    assert_eq!(
        *finalize[0],
        json!({
            "domain": "offline", "type": "finalize", "fileId": file, "path": LIGHT, "remuxed": remuxed_path(LIGHT), "variant": "light",
            "relPath": format!("media/{ITEM}/light-ms1-p720.mp4"),
        })
    );
    // Le transcodage est arrêté par le cœur : un `DELETE` au mieux, sans rien demander à l'hôte.
    let stops: Vec<_> = bench
        .host
        .http
        .requests()
        .into_iter()
        .filter(|request| request.method == HttpMethod::Delete)
        .collect();
    assert_eq!(stops.len(), 1);
    let stop = format!(
        "https://jellyfin.test/Videos/ActiveEncodings?deviceId=tentacle-dl-{}&playSessionId={session}",
        &session[..8]
    );
    assert_eq!(stops[0].url, stop);
    assert!(carries_the_user_token(
        stops[0].header_value("Authorization").unwrap_or_default()
    ));
    assert_eq!(
        bench.state(ITEM)["status"],
        "downloading",
        "le remux n'a pas encore répondu"
    );
    let remuxed = whole(true);
    (bench.files.write_bytes(&remuxed_path(LIGHT), &remuxed)).expect("le remux");
    let done = bench.ask("finalized", json!({ "fileId": file, "verdict": "ok" }));
    assert_eq!(done, json!(null));
    let row = bench.state(ITEM);
    assert_eq!(
        (&row["status"], &row["bytesDone"], &row["phase"]),
        (&json!("complete"), &json!(remuxed.len()), &json!(null))
    );
}

#[test]
fn a_playlist_that_does_not_come_is_a_cut_and_the_core_asks_again_at_the_hour() {
    let bench = Bench::direct();
    bench.open(json!({}));
    let asked = || bench.host.http.count(HttpMethod::Get, &playlist_path());
    bench.keep(light(ITEM));
    // Jellyfin ne répond pas : une coupure, datée — rien n'a été remis au pilote.
    assert_eq!(asked(), 1);
    assert!(of_type(&bench.events(), "transfer").is_empty());
    let paused = bench.state(ITEM);
    assert_eq!(
        (&paused["status"], &paused["errorCode"]),
        (&json!("paused"), &json!(null))
    );
    assert_eq!(paused["nextRetryAt"], bench.host.now_ms() + 5_000);
    // À l'heure, le cœur redemande la liste — avec une session neuve.
    bench.host.advance(5_000);
    assert_eq!(asked(), 2);
    let requests = bench.host.http.requests();
    let sessions: Vec<&str> = requests
        .iter()
        .filter(|request| request.url.contains("/main.m3u8"))
        .map(|request| query_value(&request.url, "playSessionId"))
        .collect();
    assert_ne!(sessions[0], sessions[1]);
    // Jellyfin revient : à la relance suivante, la première pièce part.
    bench.host.http.json(HttpMethod::Get, &playlist_path(), 200, PLAYLIST);
    bench.events();
    bench.host.advance(15_000);
    assert_eq!(asked(), 3);
    let (_, init) = transfer(&bench.events());
    assert!(
        init["partPath"]
            .as_str()
            .is_some_and(|path| path.ends_with("init.mp4.part"))
    );
}
