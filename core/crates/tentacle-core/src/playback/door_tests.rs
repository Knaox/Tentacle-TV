//! Le domaine, éprouvé PAR LA PORTE : une intention JSON, sa réponse JSON —
//! exactement ce qu'un client envoie et reçoit.

use serde_json::{Value, json};

use super::door_testing::{ask, ask_text};

#[test]
fn a_shared_engine_takes_what_the_device_declared() {
    let reply = ask(json!({
        "domain": "playback", "type": "engine", "name": "avplayer", "hdr": { "dolbyVision": true },
    }));
    assert_eq!(reply["status"], "ok");
    assert_eq!(reply["type"], "engine");
    assert_eq!(reply["data"]["hdr"]["dolbyVision"], true);
    assert_eq!(reply["data"]["segmentContainer"], "mp4");
}

#[test]
fn an_unknown_engine_is_refused_with_a_code() {
    let reply = ask(json!({ "domain": "playback", "type": "engine", "name": "vlc" }));
    assert_eq!(reply, json!({ "status": "refused", "code": "unknown_engine" }));
}

#[test]
fn a_stream_plan_crosses_the_door_with_its_params_in_order() {
    let engine = ask(json!({ "domain": "playback", "type": "engine", "name": "mpv" }));
    let intent = json!({
        "domain": "playback", "type": "planStream", "engine": engine["data"],
        "audio": { "Codec": "dts", "BitRate": 768000, "Channels": 6 },
        "tier": { "totalBitrate": 8384000, "height": 1080 },
    });
    let raw = ask_text(&intent.to_string());
    // L'ordre des paramètres est celui où la règle les pose : il fait l'URL.
    let video = raw.find("\"VideoCodec\"").expect("VideoCodec");
    let audio = raw.find("\"AudioCodec\"").expect("AudioCodec");
    let width = raw.find("\"MaxWidth\"").expect("MaxWidth");
    assert!(video < audio && audio < width);
    let reply: Value = serde_json::from_str(&raw).expect("la réponse est du JSON");
    assert_eq!(reply["data"]["copiesAudio"], true);
    assert_eq!(reply["data"]["params"]["AudioBitrate"], "768000");
    assert_eq!(reply["data"]["target"]["videoBitrate"], 7_616_000.0);
}

#[test]
fn transcoding_profiles_put_the_engine_first_and_the_safe_fallback_after() {
    let engine = ask(json!({ "domain": "playback", "type": "engine", "name": "mpv" }));
    let reply = ask(json!({
        "domain": "playback", "type": "transcodingProfiles", "engine": engine["data"],
        "options": { "sourceAudioCodec": "dts" },
    }));
    let profiles = reply["data"].as_array().expect("une liste de profils");
    assert_eq!(profiles[0]["Container"], "mp4");
    assert_eq!(profiles[1]["VideoCodec"], "h264");
    assert_eq!(profiles[2]["Type"], "Audio");
    assert!(profiles[2].get("VideoCodec").is_none());
}

#[test]
fn an_android_device_gets_its_engines_and_its_verdict_from_its_profile() {
    // Sans profil relevé : les moteurs d'avant, sans rien promettre de plus.
    let engines = ask(json!({ "domain": "playback", "type": "deviceEngines" }));
    assert_eq!(engines["status"], "ok");
    assert_eq!(engines["type"], "deviceEngines");
    assert_eq!(engines["data"]["exoplayer"]["engine"], "exoplayer");
    assert_eq!(engines["data"]["mpv"]["engine"], "mpv");
    // Un profil qui ne se lit pas est `null`, jamais une erreur.
    let unreadable = ask(json!({ "domain": "playback", "type": "deviceProfile", "raw": { "version": 999 } }));
    assert_eq!(unreadable["status"], "ok");
    assert_eq!(unreadable["data"], Value::Null);
    // Le niveau Lite règle les tampons et les options de mpv ; le niveau normal ne change rien.
    let lite = ask(json!({ "domain": "playback", "type": "litePolicy", "tier": "lite" }));
    assert!(
        lite["data"]["mpvOptions"]
            .as_array()
            .is_some_and(|options| !options.is_empty())
    );
    let normal = ask(json!({ "domain": "playback", "type": "litePolicy", "tier": "normal" }));
    assert_eq!(normal["data"]["mpvOptions"], json!([]));
    assert_eq!(normal["data"]["playback"], Value::Null);
}

#[test]
fn an_unknown_type_is_an_invalid_intent_not_a_panic() {
    let reply = ask(json!({ "domain": "playback", "type": "pasUneIntention" }));
    assert_eq!(reply, json!({ "status": "refused", "code": "invalid_intent" }));
}

#[test]
fn the_quality_ladder_and_the_auto_cap_follow_the_source() {
    // Une source 1080p à 12 Mb/s : « original » d'abord, puis des paliers plus légers.
    let source = json!({
        "Id": "s", "Bitrate": 12_000_000,
        "MediaStreams": [
            { "Type": "Video", "Codec": "h264", "Width": 1920, "Height": 1080, "BitRate": 11_500_000 },
            { "Type": "Audio", "Codec": "aac", "BitRate": 192_000, "Channels": 2 },
        ],
    });
    let ladder = ask(json!({ "domain": "playback", "type": "qualityLadder", "source": source }));
    let presets = ladder["data"].as_array().expect("une échelle");
    assert_eq!(presets[0]["key"], "original");
    assert!(presets.len() >= 2);
    // Un lien à 3 Mb/s ne porte pas l'original : « Auto » plafonne ; un lien large ne plafonne rien.
    let capped = ask(json!({ "domain": "playback", "type": "qualityCap", "source": source, "measuredBps": 3_000_000 }));
    assert!(capped["data"].is_object(), "{capped}");
    let free = ask(json!({ "domain": "playback", "type": "qualityCap", "source": source, "measuredBps": 80_000_000 }));
    assert_eq!(free["data"], Value::Null);
    // Débit inconnu : aucun plafond (jamais une supposition).
    let unknown = ask(json!({ "domain": "playback", "type": "qualityCap", "source": source }));
    assert_eq!(unknown["data"], Value::Null);
}

#[test]
fn a_tier_is_applied_to_the_url_jellyfin_returned() {
    let url = "/videos/abc/master.m3u8?VideoCodec=h264&AudioCodec=aac&VideoBitrate=139616000&AudioBitrate=384000&MaxWidth=3840";
    let reply = ask(json!({
        "domain": "playback", "type": "applyTranscodeTarget", "url": url,
        "tier": { "totalBitrate": 4_384_000, "height": 720 },
    }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let applied = reply["data"].as_str().expect("une adresse");
    assert!(
        applied.contains("VideoBitrate=4000000") && applied.contains("MaxWidth=1280"),
        "{applied}"
    );
}

#[test]
fn a_native_player_gets_its_stream_url_direct_play_first() {
    let context = json!({ "baseUrl": "https://jellyfin.test", "deviceId": "appareil", "accessToken": "jeton", "useCredentials": false });
    // Sans palier ni refus de la lecture directe : le fichier tel quel.
    let direct = ask(json!({ "domain": "playback", "type": "buildStreamUrl", "context": context, "itemId": "abc" }));
    assert_eq!(direct["status"], "ok", "{direct}");
    let url = direct["data"].as_str().expect("une adresse");
    assert!(
        url.starts_with("https://jellyfin.test/Videos/abc/stream?") && url.contains("Static=true"),
        "{url}"
    );
    // Avec un palier : le plan de flux décide (HEVC en tête pour mpv, définition du palier).
    let engine = ask(json!({ "domain": "playback", "type": "engine", "name": "mpv" }));
    let tiered = ask(json!({
        "domain": "playback", "type": "buildStreamUrl", "context": context, "itemId": "abc",
        "options": { "maxBitrate": 4_384_000, "maxHeight": 720, "engine": engine["data"] },
    }));
    let url = tiered["data"].as_str().expect("une adresse");
    assert!(
        url.contains("master.m3u8") && url.contains("VideoCodec=hevc%2Ch264") && url.contains("MaxHeight=720"),
        "{url}"
    );
}
