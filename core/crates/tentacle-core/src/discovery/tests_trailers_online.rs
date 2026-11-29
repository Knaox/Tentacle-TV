//! Les bandes-annonces YouTube en connexion DIRECTE, éprouvées PAR LA PORTE :
//! Jellyfin dit les adresses (`RemoteTrailers`), l'appareil résout la vidéo
//! lui-même — sans serveur Tentacle, sans vue web —, et le lecteur reçoit un
//! maître réécrit (H.264, une piste, jamais un doublage par IA). YouTube est
//! SIMULÉ : aucune requête réelle ici.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

const FILM: &str = "0123456789abcdef0123456789abcdef";
const VIDEO: &str = "dQw4w9WgXcQ";
const OTHER: &str = "a_b-c_d-e_f";
const GV: &str = "https://manifest.googlevideo.com/api/manifest/hls_playlist/expire/4102444800/id/x";
const MANIFEST: &str = "/api/manifest/hls_variant/expire/4102444800/id/x/file/index.m3u8";
const PLAYER: &str = "/youtubei/v1/player";

/// Un maître à deux pistes : un doublage AUTOMATIQUE français, l'originale américaine (attributs relevés).
fn master() -> String {
    let track = |content: &str, lang: &str, xtags: &str, name: &str| {
        format!(
            "#EXT-X-MEDIA:URI=\"{GV}/itag/234/sgoap/itag%3D140%3Bxtags%3Dacont%3D{content}:lang%3D{lang}/index.m3u8\",TYPE=AUDIO,GROUP-ID=\"234\",LANGUAGE=\"{lang}\",NAME=\"{name}\",YT-EXT-XTAGS=\"{xtags}\",DEFAULT=NO,AUTOSELECT=YES"
        )
    };
    let variant = |itag: u32, bandwidth: u32, codecs: &str, size: &str| {
        format!(
            "#EXT-X-STREAM-INF:BANDWIDTH={bandwidth},CODECS=\"{codecs},mp4a.40.2\",RESOLUTION={size},AUDIO=\"234\",CLOSED-CAPTIONS=NONE\n{GV}/itag/{itag}/index.m3u8"
        )
    };
    [
        "#EXTM3U".to_owned(),
        "#EXT-X-INDEPENDENT-SEGMENTS".to_owned(),
        track(
            "dubbed-auto",
            "fr-FR",
            "ChQKBWFjb250EgtkdWJiZWQtYXV0bwoNCgRsYW5nEgVmci1GUg",
            "Français (France) - dubbed-auto",
        ),
        track(
            "original",
            "en-US",
            "ChEKBWFjb250EghvcmlnaW5hbAoNCgRsYW5nEgVlbi1VUw",
            "American English - original",
        ),
        variant(230, 742_303, "avc1.4D401E", "640x360"),
        variant(232, 1_283_076, "avc1.4D401F", "1280x720"),
        variant(270, 3_581_454, "avc1.640028", "1920x1080"),
        variant(248, 2_900_000, "vp09.00.40.08", "1920x1080"),
        variant(313, 9_000_000, "avc1.640033", "3840x2160"),
        String::new(),
    ]
    .join("\n")
}

fn playable() -> Value {
    json!({
        "playabilityStatus": { "status": "OK" },
        "streamingData": { "hlsManifestUrl": format!("https://manifest.googlevideo.com{MANIFEST}"), "adaptiveFormats": [] },
        "responseContext": { "visitorData": "visiteur-2" },
    })
}

fn refused(reason: &str) -> Value {
    json!({
        "playabilityStatus": { "status": "LOGIN_REQUIRED", "reason": reason },
        "responseContext": { "visitorData": "visiteur-1" },
    })
}

/// Un film qui n'a QUE des adresses YouTube, face à un YouTube qui veut d'abord un visiteur.
fn host() -> TestHost {
    let host = TestHost::with_direct_session();
    let item = json!({
        "Id": FILM, "Type": "Movie", "Name": "Le Film",
        "RemoteTrailers": [
            { "Url": format!("https://www.youtube.com/watch?v={VIDEO}"), "Name": "Le Film - Bande Annonce [VF]" },
            { "Url": format!("https://www.youtube.com/watch?v={OTHER}"), "Name": "Le Film - Making of" },
        ],
    });
    host.http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items/{FILM}"),
        200,
        &item.to_string(),
    );
    host.http.json(
        HttpMethod::Post,
        PLAYER,
        200,
        &refused("Sign in to confirm you’re not a bot").to_string(),
    );
    host.http.json(HttpMethod::Post, PLAYER, 200, &playable().to_string());
    host.http.json(HttpMethod::Get, MANIFEST, 200, &master());
    // La langue de l'interface, telle que l'app la dit au moteur.
    host.ask(json!({ "domain": "session", "type": "configure", "language": "fr" }));
    host
}

fn fiche(host: &TestHost) -> Value {
    host.ask(json!({
        "domain": "discovery", "type": "ficheTrailers", "itemId": FILM, "lang": "fr-FR",
        "playable": ["local", "youtube", "dailymotion"],
    }))
}

fn stream(host: &TestHost, video: &str) -> Value {
    host.ask(
        json!({ "domain": "discovery", "type": "trailerStream", "playback": { "kind": "youtube", "ytId": video } }),
    )
}

fn preview(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "discovery", "type": "trailerPreview", "itemId": FILM, "lang": "fr-FR" }))
}

fn player_calls(host: &TestHost) -> usize {
    host.http.count(HttpMethod::Post, PLAYER)
}

#[test]
fn the_fiche_lists_the_trailer_jellyfin_knows_and_the_device_resolves_it_itself() {
    let host = host();
    let reply = fiche(&host);
    assert_eq!(reply["status"], "ok", "{reply}");
    let data = &reply["data"];
    // La bande-annonce, pas le bonus ; sa source est Jellyfin, sa version dite par son libellé.
    assert_eq!(data["catalog"], true);
    assert_eq!(data["entries"].as_array().map(Vec::len), Some(1), "{data}");
    assert_eq!(
        data["entries"][0]["playback"],
        json!({ "kind": "youtube", "ytId": VIDEO })
    );
    assert_eq!(data["entries"][0]["source"], "jellyfin");
    assert_eq!(data["entries"][0]["version"], "localized");
    assert_eq!(data["target"]["kind"], "relay");
    // Lister ne demande rien à YouTube.
    assert_eq!(player_calls(&host), 0);

    let reply = stream(&host, VIDEO);
    assert_eq!(reply["data"]["status"], "ready", "{reply}");
    let url = reply["data"]["stream"]["url"].as_str().unwrap_or_default();
    assert_eq!(reply["data"]["stream"]["hls"], true);
    // Le maître voyage dans l'adresse : la 1080p H.264 seule, ni VP9 ni 4K, les adresses de YouTube telles quelles.
    assert!(url.starts_with("memory://#EXTM3U\n"), "{url}");
    assert!(
        url.contains("/itag/270/index.m3u8") && !url.contains("/itag/232/"),
        "{url}"
    );
    assert!(!url.contains("vp09") && !url.contains("/itag/313/"), "{url}");
    // UNE piste : l'originale, par défaut — jamais le doublage automatique.
    assert!(!url.contains("dubbed-auto"), "{url}");
    assert_eq!(url.matches("#EXT-X-MEDIA:").count(), 1);
    assert!(url.contains("NAME=\"American English - original\"") && url.contains("DEFAULT=YES"));
    let headers = reply["data"]["headers"].as_array().expect("des en-têtes");
    assert_eq!(headers[0]["name"], "User-Agent");
    // Deux demandes au lecteur (la seconde avec l'identifiant de visiteur), une du maître — puis plus rien.
    assert_eq!(player_calls(&host), 2);
    let second = host
        .http
        .requests()
        .into_iter()
        .filter(|r| r.url.contains(PLAYER))
        .nth(1);
    assert_eq!(
        second
            .and_then(|r| r.header_value("X-Goog-Visitor-Id").map(str::to_owned))
            .as_deref(),
        Some("visiteur-1")
    );
    assert_eq!(stream(&host, VIDEO)["data"]["status"], "ready");
    assert_eq!(player_calls(&host), 2);
    assert_eq!(host.http.count(HttpMethod::Get, MANIFEST), 1);
    // Rien n'est jamais demandé à un serveur Tentacle, et aucun jeton ne part chez YouTube.
    assert!(host.http.urls().iter().all(|url| !url.contains("/api/trailers")));
    let leaked = host
        .http
        .requests()
        .into_iter()
        .filter(|r| r.url.contains("youtube.com") || r.url.contains("googlevideo.com"));
    assert!(
        leaked
            .into_iter()
            .all(|r| r.header_value("Authorization").is_none() && r.header_value("X-Emby-Token").is_none())
    );

    // La « VF » jouait l'originale anglaise : la fiche le dit désormais (une VO) — la version DITE
    // est celle qu'on entend.
    assert_eq!(fiche(&host)["data"]["entries"][0]["version"], "original");
}

#[test]
fn the_preview_plays_the_same_video_with_its_levels_and_shares_what_is_resolved() {
    let host = host();
    let reply = preview(&host);
    assert_eq!(reply["data"]["status"], "found", "{reply}");
    let data = &reply["data"];
    assert_eq!(data["stream"]["hls"], true);
    assert_eq!(data["heights"], json!([1080.0, 720.0, 360.0]));
    assert_eq!(data["burnedSubtitles"], false);
    assert!(data["ttlMs"].as_f64().is_some_and(|ttl| ttl > 0.0));
    let url = data["stream"]["url"].as_str().unwrap_or_default();
    // Le maître entier (le départ se choisit d'après la mini-carte), la 720p en tête.
    assert!(
        url.contains("/itag/232/") && url.contains("/itag/270/") && !url.contains("dubbed-auto"),
        "{url}"
    );
    assert!(url.find("/itag/232/") < url.find("/itag/230/"));
    // La visionneuse ouverte ensuite ne redemande rien à YouTube.
    let calls = player_calls(&host);
    assert_eq!(stream(&host, VIDEO)["data"]["status"], "ready");
    assert_eq!(player_calls(&host), calls);
}

#[test]
fn when_youtube_blocks_the_address_everything_stops_and_the_screen_is_told() {
    let host = TestHost::with_direct_session();
    let blocked = refused("Sign in to confirm you’re not a bot").to_string();
    host.http.json(HttpMethod::Post, PLAYER, 200, &blocked);
    // Bridé même AVEC un identifiant de visiteur : l'adresse est sous vérification.
    let reply = stream(&host, VIDEO);
    assert_eq!(reply["data"]["status"], "embed", "{reply}");
    assert_eq!(player_calls(&host), 2);
    // Le disjoncteur est ouvert : UNE lecture-sonde passe (un geste de l'utilisateur), puis plus rien
    // — ni lecture, ni aperçu.
    assert_eq!(stream(&host, OTHER)["data"]["status"], "embed");
    assert_eq!(player_calls(&host), 4);
    assert_eq!(stream(&host, VIDEO)["data"]["status"], "embed");
    assert_eq!(player_calls(&host), 4);
    // Trente minutes plus tard, YouTube répond de nouveau.
    host.advance(31 * 60_000);
    host.http.json(HttpMethod::Post, PLAYER, 200, &playable().to_string());
    host.http.json(HttpMethod::Get, MANIFEST, 200, &master());
    assert_eq!(stream(&host, OTHER)["data"]["status"], "ready");
}

#[test]
fn a_video_that_is_gone_is_said_once_and_a_forged_identifier_never_leaves() {
    let host = TestHost::with_direct_session();
    let gone = json!({ "playabilityStatus": { "status": "ERROR", "reason": "Video unavailable" } });
    host.http.json(HttpMethod::Post, PLAYER, 200, &gone.to_string());
    assert_eq!(stream(&host, VIDEO)["data"]["status"], "unavailable");
    assert_eq!(stream(&host, VIDEO)["data"]["status"], "unavailable");
    assert_eq!(player_calls(&host), 1);
    // Dailymotion (AlloCiné) n'existe qu'avec un serveur.
    let daily = host.ask(json!({ "domain": "discovery", "type": "trailerStream", "playback": { "kind": "dailymotion", "videoId": "x8abc12" } }));
    assert_eq!(daily["data"]["status"], "unavailable", "{daily}");
    let forged = stream(&host, "x&v=autre..");
    assert_eq!(forged["status"], "refused", "{forged}");
    assert_eq!(player_calls(&host), 1);
    // Une panne de réseau : passager, redemandé après quinze secondes.
    let down = TestHost::with_direct_session();
    down.http
        .fail(HttpMethod::Post, PLAYER, crate::host::TransportError::Unreachable);
    assert_eq!(stream(&down, VIDEO)["data"]["status"], "failed");
    down.http.json(HttpMethod::Post, PLAYER, 200, &playable().to_string());
    down.http.json(HttpMethod::Get, MANIFEST, 200, &master());
    assert_eq!(stream(&down, VIDEO)["data"]["status"], "failed");
    down.advance(16_000);
    assert_eq!(stream(&down, VIDEO)["data"]["status"], "ready");
}
