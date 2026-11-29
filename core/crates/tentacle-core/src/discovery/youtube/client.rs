//! La DEMANDE faite à YouTube pour une vidéo, et la lecture de sa réponse —
//! ce que yt-dlp fait avec son client `visionos` (relevé dans yt-dlp
//! 2026.08.19 et rejoué à la main le 2026-11-24) : `POST /youtubei/v1/player`
//! avec le contexte d'un casque Apple rend, SANS défi JavaScript ni page web,
//! un maître HLS « à la Apple » (H.264 jusqu'en 1080p, audio en pistes à part).
//! Sans identifiant de visiteur, YouTube répond « confirmez que vous n'êtes pas
//! un robot »… et donne cet identifiant dans la réponse : la demande se rejoue
//! une fois avec lui.
//!
//! ⚠️ FRAGILE par nature : ce profil est une DONNÉE (`VISION`), à remonter
//! quand YouTube change — c'est la seule chose qu'une mise à jour doit toucher.
//! Rien ici ne lit une signature ni n'exécute de JavaScript. Module pur.

use serde_json::{Value, json};

use super::guard::BlockKind;
use crate::host::HttpRequest;

/// Le profil d'un client de YouTube (son « contexte InnerTube »).
#[derive(Clone, Copy, Debug)]
pub struct ClientProfile {
    pub name: &'static str,
    pub version: &'static str,
    /// `X-YouTube-Client-Name`.
    pub id: &'static str,
    pub device_make: &'static str,
    pub device_model: &'static str,
    pub os_name: &'static str,
    pub os_version: &'static str,
    pub user_agent: &'static str,
}

/// Le client `visionos` de yt-dlp 2026.08.19 (`extractor/youtube/_base.py`).
pub const VISION: ClientProfile = ClientProfile {
    name: "VISIONOS",
    version: "1.02",
    id: "101",
    device_make: "Apple",
    device_model: "RealityDevice17,1",
    os_name: "visionOS",
    os_version: "26.5.23O471",
    user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15",
};

const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const ORIGIN: &str = "https://www.youtube.com";
/// Une réponse du lecteur pèse quelques dizaines de Ko ; au-delà, ce n'en est pas une.
const MAX_PLAYER_BYTES: usize = 2 * 1024 * 1024;
pub const REQUEST_TIMEOUT_MS: u32 = 8_000;

/// Un identifiant de vidéo YouTube : onze caractères `[\w-]`.
pub fn is_video_id(text: &str) -> bool {
    text.len() == 11
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// La demande du lecteur pour `video_id`, avec l'identifiant de visiteur s'il est connu.
pub fn player_request(profile: &ClientProfile, video_id: &str, visitor: Option<&str>) -> HttpRequest {
    let mut client = json!({
        "clientName": profile.name,
        "clientVersion": profile.version,
        "deviceMake": profile.device_make,
        "deviceModel": profile.device_model,
        "userAgent": profile.user_agent,
        "osName": profile.os_name,
        "osVersion": profile.os_version,
        "hl": "en",
        "timeZone": "UTC",
        "utcOffsetMinutes": 0,
    });
    if let Some(visitor) = visitor {
        client["visitorData"] = Value::from(visitor);
    }
    let body = json!({
        "context": { "client": client },
        "videoId": video_id,
        "playbackContext": { "contentPlaybackContext": { "html5Preference": "HTML5_PREF_WANTS" } },
        "contentCheckOk": true,
        "racyCheckOk": true,
    });
    let mut request = HttpRequest::post(PLAYER_URL)
        .json(&body)
        .header("X-YouTube-Client-Name", profile.id)
        .header("X-YouTube-Client-Version", profile.version)
        .header("Origin", ORIGIN)
        .header("User-Agent", profile.user_agent)
        .timeout(REQUEST_TIMEOUT_MS)
        .max_response(MAX_PLAYER_BYTES);
    if let Some(visitor) = visitor {
        request = request.header("X-Goog-Visitor-Id", visitor);
    }
    request
}

/// Ce que la réponse du lecteur dit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlayerReading {
    /// La vidéo se lit : son maître HLS, et les adresses de ses formats (l'inventaire des pistes).
    Ready {
        manifest_url: String,
        format_urls: Vec<String>,
    },
    /// YouTube veut un identifiant de visiteur, et le donne : rejouer avec lui.
    NeedsVisitor(String),
    /// YouTube bride l'ADRESSE (toutes les vidéos échoueraient pareil).
    Blocked(BlockKind),
    /// La vidéo n'existe pas pour nous : retirée, privée, soumise à un âge, bloquée dans le pays.
    Gone,
    /// La vidéo existe mais ce client n'en reçoit aucun flux lisible (une vidéo « pour enfants »).
    NoStream,
    /// Réponse illisible : passager.
    Unreadable,
}

fn mentions(text: &str, words: &[&str]) -> bool {
    let lower = text.to_lowercase();
    words.iter().any(|word| lower.contains(word))
}

/// Une adresse `https` d'un hôte de YouTube (`*.googlevideo.com`, `*.youtube.com`) : jamais
/// une adresse quelconque lue dans une réponse n'est donnée au lecteur.
pub fn is_youtube_media_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.to_ascii_lowercase();
    let plain = !host.is_empty()
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-');
    plain
        && [".googlevideo.com", ".youtube.com"]
            .iter()
            .any(|suffix| host.ends_with(suffix))
}

/// Lit la réponse du lecteur. `sent_visitor` : la demande portait déjà un identifiant de visiteur.
pub fn read_player(body: &Value, sent_visitor: bool) -> PlayerReading {
    let Some(playability) = body.get("playabilityStatus").filter(|status| status.is_object()) else {
        return PlayerReading::Unreadable;
    };
    let status = playability.get("status").and_then(Value::as_str).unwrap_or("");
    let reason = playability.get("reason").and_then(Value::as_str).unwrap_or("");
    if status == "OK" {
        let streaming = body.get("streamingData");
        let manifest = streaming
            .and_then(|data| data.get("hlsManifestUrl"))
            .and_then(Value::as_str)
            .filter(|url| is_youtube_media_url(url));
        let Some(manifest_url) = manifest else {
            return PlayerReading::NoStream;
        };
        let format_urls = streaming
            .and_then(|data| data.get("adaptiveFormats"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|format| format.get("url").and_then(Value::as_str))
            .map(str::to_owned)
            .collect();
        return PlayerReading::Ready {
            manifest_url: manifest_url.to_owned(),
            format_urls,
        };
    }
    // « Sign in to confirm you’re not a bot » (apostrophe droite ou courbe), un défi captcha.
    if mentions(reason, &["not a bot", "not a robot", "captcha"]) {
        let visitor = body
            .pointer("/responseContext/visitorData")
            .and_then(Value::as_str)
            .filter(|visitor| !visitor.is_empty() && !sent_visitor);
        return match visitor {
            Some(visitor) => PlayerReading::NeedsVisitor(visitor.to_owned()),
            None => PlayerReading::Blocked(BlockKind::Bot),
        };
    }
    if mentions(
        reason,
        &[
            "try again later",
            "unusual traffic",
            "rate limit",
            "rate-limit",
            "ratelimit",
        ],
    ) {
        return PlayerReading::Blocked(BlockKind::Limit);
    }
    match status {
        "LOGIN_REQUIRED"
        | "UNPLAYABLE"
        | "ERROR"
        | "AGE_VERIFICATION_REQUIRED"
        | "AGE_CHECK_REQUIRED"
        | "CONTENT_CHECK_REQUIRED"
        | "LIVE_STREAM_OFFLINE" => PlayerReading::Gone,
        _ => PlayerReading::Unreadable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_is_the_one_of_the_headset_client_and_carries_the_visitor_when_known() {
        let bare = player_request(&VISION, "dQw4w9WgXcQ", None);
        assert_eq!(bare.url, PLAYER_URL);
        assert_eq!(bare.header_value("x-youtube-client-name"), Some("101"));
        assert_eq!(bare.header_value("User-Agent"), Some(VISION.user_agent));
        assert_eq!(bare.header_value("X-Goog-Visitor-Id"), None);
        let body: Value = serde_json::from_slice(bare.body.as_deref().unwrap_or_default()).unwrap_or_default();
        assert_eq!(body["videoId"], "dQw4w9WgXcQ");
        assert_eq!(body["context"]["client"]["clientName"], "VISIONOS");
        assert_eq!(body["context"]["client"].get("visitorData"), None);

        let known = player_request(&VISION, "dQw4w9WgXcQ", Some("visiteur"));
        assert_eq!(known.header_value("X-Goog-Visitor-Id"), Some("visiteur"));
        let body: Value = serde_json::from_slice(known.body.as_deref().unwrap_or_default()).unwrap_or_default();
        assert_eq!(body["context"]["client"]["visitorData"], "visiteur");
    }

    #[test]
    fn a_refusal_for_lack_of_visitor_is_replayed_once_then_it_is_a_block() {
        let refused = json!({
            "playabilityStatus": { "status": "LOGIN_REQUIRED", "reason": "Sign in to confirm you’re not a bot" },
            "responseContext": { "visitorData": "abc" },
        });
        assert_eq!(read_player(&refused, false), PlayerReading::NeedsVisitor("abc".into()));
        assert_eq!(read_player(&refused, true), PlayerReading::Blocked(BlockKind::Bot));
        let limited = json!({ "playabilityStatus": { "status": "UNPLAYABLE", "reason": "This content isn't available, try again later." } });
        assert_eq!(read_player(&limited, true), PlayerReading::Blocked(BlockKind::Limit));
    }

    #[test]
    fn a_playable_video_gives_its_master_only_from_a_youtube_host() {
        let ready = |manifest: &str| {
            json!({
                "playabilityStatus": { "status": "OK" },
                "streamingData": {
                    "hlsManifestUrl": manifest,
                    "adaptiveFormats": [{ "url": "https://rr1---sn-x.googlevideo.com/videoplayback?itag=140" }, { "itag": 18 }],
                },
            })
        };
        let good = "https://manifest.googlevideo.com/api/manifest/hls_variant/expire/1/id/x/file/index.m3u8";
        assert_eq!(
            read_player(&ready(good), true),
            PlayerReading::Ready {
                manifest_url: good.to_owned(),
                format_urls: vec!["https://rr1---sn-x.googlevideo.com/videoplayback?itag=140".to_owned()],
            }
        );
        for bad in [
            "http://manifest.googlevideo.com/x.m3u8",
            "https://googlevideo.com.evil.test/x.m3u8",
            "https://evil.test/?u=.googlevideo.com",
            "https://user@manifest.googlevideo.com/x.m3u8",
            "",
        ] {
            assert_eq!(read_player(&ready(bad), true), PlayerReading::NoStream, "{bad}");
        }
        assert_eq!(
            read_player(&json!({ "playabilityStatus": { "status": "OK" } }), true),
            PlayerReading::NoStream
        );
    }

    #[test]
    fn a_video_that_is_not_for_us_is_gone_and_anything_else_is_unreadable() {
        for (status, reason) in [
            ("ERROR", "Video unavailable"),
            ("LOGIN_REQUIRED", "This video is private"),
            ("LOGIN_REQUIRED", "Sign in to confirm your age"),
            (
                "UNPLAYABLE",
                "The uploader has not made this video available in your country",
            ),
        ] {
            let body = json!({ "playabilityStatus": { "status": status, "reason": reason } });
            assert_eq!(read_player(&body, true), PlayerReading::Gone, "{reason}");
        }
        assert_eq!(read_player(&json!({}), true), PlayerReading::Unreadable);
        assert_eq!(
            read_player(&json!({ "playabilityStatus": { "status": "???" } }), true),
            PlayerReading::Unreadable
        );
        assert!(is_video_id("a_b-c_d-e_f") && !is_video_id("trop-court") && !is_video_id("dQw4w9WgXc!"));
    }
}
