//! Le transcodage du mode Allégé, tel que Jellyfin le reçoit : les paliers,
//! et la requête — progressive (`stream.mp4`, celle du serveur Tentacle) ou
//! HLS (`main.m3u8`, celle du mode direct, prise segment par segment).
//!
//! Portage de `services/offlinePrepare/lightStream.ts` (backend), dont les
//! trois premiers paliers sont le miroir de `core/presets.ts` (offline-core).
//!
//! `pmax` = QUALITÉ D'ORIGINE EN MP4, pour les appareils qui ne lisent pas le
//! MKV : aucun plafond de débit (Jellyfin REFUSE la copie dès qu'un débit est
//! demandé et que celui de la source est inconnu), l'image H.264/HEVC est
//! recopiée telle quelle. Le son passe TOUJOURS en AAC : copié en ac3/eac3
//! vers un MP4, Jellyfin écrit un fichier sans `moov` (mesuré).
//!
//! ⚠️ JAMAIS `context=Static` : il demande un MP4 dont l'index s'écrit EN
//! DERNIER, alors que Jellyfin sert le fichier pendant que ffmpeg l'écrit.

use crate::playback::plan::Params;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscodePreset {
    /// Le premier codec est la cible d'un réencodage, toute la liste autorise la copie.
    pub video_codec: &'static str,
    pub audio_codec: &'static str,
    pub video_bit_rate: Option<i64>,
    pub audio_bit_rate: Option<i64>,
    pub max_height: Option<i64>,
    /// Plafond de canaux — un MAXIMUM : une source stéréo n'est pas gonflée.
    pub max_audio_channels: Option<i64>,
}

const fn recompress(video_bit_rate: i64, audio_bit_rate: i64, max_height: i64) -> TranscodePreset {
    TranscodePreset {
        video_codec: "h264",
        audio_codec: "aac",
        video_bit_rate: Some(video_bit_rate),
        audio_bit_rate: Some(audio_bit_rate),
        max_height: Some(max_height),
        max_audio_channels: None,
    }
}

/// ⚠️ Les identifiants traversent (base locale, URL du serveur) : jamais renommés.
pub const TRANSCODE_PRESETS: [(&str, TranscodePreset); 4] = [
    ("p1080", recompress(8_000_000, 192_000, 1080)),
    ("p720", recompress(4_000_000, 160_000, 720)),
    ("p480", recompress(1_500_000, 128_000, 480)),
    (
        "pmax",
        TranscodePreset {
            video_codec: "h264,hevc",
            audio_codec: "aac",
            video_bit_rate: None,
            audio_bit_rate: None,
            max_height: None,
            max_audio_channels: Some(6),
        },
    ),
];

/// Le palier qui recopie l'image ; il ne dépend PAS du droit de conversion.
pub const REMUX_PRESET_ID: &str = "pmax";

pub fn preset(id: &str) -> Option<TranscodePreset> {
    TRANSCODE_PRESETS
        .iter()
        .find(|(known, _)| *known == id)
        .map(|(_, preset)| *preset)
}

/// `^[0-9a-fA-F-]{32,36}$`.
pub fn is_item_id(value: &str) -> bool {
    (32..=36).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

/// Ce qu'un client demande : le titre, la source, le palier, les pistes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightRequest {
    pub item_id: String,
    pub preset_id: String,
    pub preset: TranscodePreset,
    pub media_source_id: Option<String>,
    pub audio_stream_index: Option<i64>,
    pub burn_subtitle_index: Option<i64>,
}

/// Une piste : un entier de 0 à 999, sinon rien.
fn stream_index(value: Option<i64>) -> Option<i64> {
    value.filter(|index| (0..1000).contains(index))
}

/// La demande, ou `None` si le titre ou le palier ne tiennent pas. Palier
/// absent : `p720`. Une source mal formée est ignorée, pas refusée.
pub fn light_request(
    item_id: &str,
    preset_id: Option<&str>,
    media_source_id: Option<&str>,
    audio_stream_index: Option<i64>,
    burn_subtitle_index: Option<i64>,
) -> Option<LightRequest> {
    let preset_id = preset_id.unwrap_or("p720");
    let preset = preset(preset_id).filter(|_| is_item_id(item_id))?;
    Some(LightRequest {
        item_id: item_id.to_owned(),
        preset_id: preset_id.to_owned(),
        preset,
        media_source_id: media_source_id
            .filter(|id| !id.is_empty() && is_item_id(id))
            .map(str::to_owned),
        audio_stream_index: stream_index(audio_stream_index),
        burn_subtitle_index: stream_index(burn_subtitle_index),
    })
}

/// `Number.parseInt(raw, 10)` gardé seulement s'il tient entre 0 et 999.
fn parse_stream_index(raw: Option<&str>) -> Option<i64> {
    let rest = raw?.trim_start_matches(crate::text::is_js_whitespace);
    let (negative, digits) = match rest.as_bytes().first() {
        Some(b'-') => (true, &rest[1..]),
        Some(b'+') => (false, &rest[1..]),
        _ => (false, rest),
    };
    let count = digits.bytes().take_while(u8::is_ascii_digit).count();
    if count == 0 {
        return None;
    }
    // Les zéros de tête ne comptent pas ; au-delà de trois chiffres utiles,
    // la valeur dépasse 999 de toute façon.
    let significant = digits[..count].trim_start_matches('0');
    if significant.len() > 3 {
        return None;
    }
    let value: i64 = if significant.is_empty() {
        0
    } else {
        significant.parse().ok()?
    };
    stream_index(Some(if negative { -value } else { value }))
}

/// La demande lue dans une URL (`?preset=…&mediaSourceId=…`) — pendant de
/// `parseLightRequest`, pour le jour où le serveur chargera ce cœur.
pub fn parse_light_request(item_id: &str, query: &[(String, String)]) -> Option<LightRequest> {
    let get = |key: &str| {
        query
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    };
    let mut request = light_request(item_id, get("preset"), get("mediaSourceId"), None, None)?;
    request.audio_stream_index = parse_stream_index(get("audioStreamIndex"));
    request.burn_subtitle_index = parse_stream_index(get("burnSubtitleIndex"));
    Some(request)
}

/// La session de transcodage : ce qu'il faut pour l'arrêter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightSession {
    pub play_session_id: String,
    pub device_id: String,
}

/// Ce que les deux recettes ont en commun, après leur tête.
fn set_preset_params(params: &mut Params, request: &LightRequest) {
    let preset = &request.preset;
    for (key, value) in [
        ("videoBitRate", preset.video_bit_rate),
        ("audioBitRate", preset.audio_bit_rate),
        ("maxHeight", preset.max_height),
        ("maxAudioChannels", preset.max_audio_channels),
    ] {
        if let Some(value) = value {
            params.set(key, value.to_string());
        }
    }
    if let Some(source) = &request.media_source_id {
        params.set("mediaSourceId", source.as_str());
    }
    if let Some(index) = request.audio_stream_index {
        params.set("audioStreamIndex", index.to_string());
    }
    if let Some(index) = request.burn_subtitle_index {
        params.set("subtitleStreamIndex", index.to_string());
        params.set("subtitleMethod", "Encode");
    }
}

/// La requête PROGRESSIVE (`Videos/{id}/stream.mp4`) — celle du serveur
/// Tentacle, à l'identique (`lightStreamParams`).
pub fn light_stream_params(request: &LightRequest, session: &LightSession) -> Params {
    let mut params = Params::default();
    params.set("static", "false");
    params.set("container", "mp4");
    params.set("videoCodec", request.preset.video_codec);
    params.set("audioCodec", request.preset.audio_codec);
    params.set("deviceId", session.device_id.as_str());
    params.set("playSessionId", session.play_session_id.as_str());
    // Copie de flux autorisée sous le plafond de débit : une source déjà
    // h264/aac plus légère que le palier est remuxée sans réencodage.
    params.set("allowVideoStreamCopy", "true");
    params.set("allowAudioStreamCopy", "true");
    set_preset_params(&mut params, request);
    params
}

/// Un allégé pris en HLS se reprend-il AU SEGMENT ? Seulement quand l'image
/// est réencodée : Jellyfin force alors une image clé à chaque frontière de
/// segment, et un ffmpeg relancé au segment N repart exactement là. Une image
/// COPIÉE se coupe sur les images clés de la source : relancé, ffmpeg repart
/// de l'image clé d'AVANT la frontière, et le raccord porterait des images en
/// double. Le remux (`pmax`) repart donc de zéro, comme aujourd'hui.
pub fn resumes_at_segment(request: &LightRequest) -> bool {
    request.preset_id != REMUX_PRESET_ID
}

/// La requête HLS (`Videos/{id}/main.m3u8`) du mode DIRECT : la recette du
/// serveur, en segments fMP4. Un palier qui se reprend au segment INTERDIT la
/// copie de l'image (voir `resumes_at_segment`) : c'est le prix de la reprise.
pub fn light_hls_params(request: &LightRequest, session: &LightSession) -> Params {
    let mut params = Params::default();
    params.set("segmentContainer", "mp4");
    params.set("videoCodec", request.preset.video_codec);
    params.set("audioCodec", request.preset.audio_codec);
    params.set("deviceId", session.device_id.as_str());
    params.set("playSessionId", session.play_session_id.as_str());
    let copy_video = if resumes_at_segment(request) { "false" } else { "true" };
    params.set("allowVideoStreamCopy", copy_video);
    params.set("allowAudioStreamCopy", "true");
    set_preset_params(&mut params, request);
    // Mesuré sur Jellyfin 10.11.11 : en HLS, `maxHeight` SEUL est ignoré (la
    // définition est recalculée d'après le débit — un palier 480p sortait en
    // 720p). Avec la largeur, elle est tenue : 16:9, paire.
    if let Some(height) = request.preset.max_height {
        params.set("maxWidth", (((height * 16 + 9) / 18) * 2).to_string());
    }
    params
}
