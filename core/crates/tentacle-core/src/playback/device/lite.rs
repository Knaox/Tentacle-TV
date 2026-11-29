//! La lecture en mode LITE (Android TV faibles : box net+, 4 × Cortex-A53,
//! 2 Go, Wi-Fi seul) — une règle pure : le niveau de l'appareil en entrée, les
//! réglages des moteurs en sortie. Les adaptateurs (vues natives d'Exo et de
//! mpv) ne font qu'APPLIQUER.
//!
//! Portage à l'identique de `litePlayback.ts` (shared). Le niveau est un
//! TRAIT (`normal` | `lite`), décidé ailleurs (détection de l'appareil). En
//! `normal` — l'Apple TV, la Shield — rien ne change : chaque fonction rend
//! `None` ou une liste vide, et le natif garde ses valeurs d'avant, à l'octet
//! près.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::media_profile::PassthroughEncoding;
use crate::playback::engines::EngineCapabilities;
use crate::playback::js_number::js_number_string;

/// Le niveau de l'appareil (`PlaybackTier` d'origine).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum LitePlaybackTier {
    Normal,
    Lite,
}

/// Le contrôle de tampon d'ExoPlayer (`DefaultLoadControl`). Les octets cibles
/// passent AVANT la durée (`prioritizeTimeOverSizeThresholds` faux, le défaut
/// de Media3) : le tampon s'arrête à `targetBufferBytes`, même sous
/// `minBufferMs`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExoBufferPolicy {
    pub min_buffer_ms: f64,
    pub max_buffer_ms: f64,
    pub buffer_for_playback_ms: f64,
    pub buffer_for_playback_after_rebuffer_ms: f64,
    /// Plafond du tampon, en octets ; `null` : celui de Media3 (calculé des pistes).
    pub target_buffer_bytes: Option<f64>,
}

/// Le tampon d'avant, celui du mode normal (`ExoPlayerFactory.createLoadControl`) :
/// 50 s au moins, 300 s au plus. Sans plafond fixé, Media3 en prend un des
/// pistes : 131 Mio pour la vidéo, atteint par tout flux au-delà de ~3,5 Mb/s
/// sur 300 s — DANS le tas Java, sur une box dont toute l'app doit tenir en
/// 100 à 200 Mo avant le lowmemorykiller.
pub const NORMAL_EXO_BUFFER: ExoBufferPolicy = ExoBufferPolicy {
    min_buffer_ms: 50_000.0,
    max_buffer_ms: 300_000.0,
    buffer_for_playback_ms: 2_500.0,
    buffer_for_playback_after_rebuffer_ms: 5_000.0,
    target_buffer_bytes: None,
};

const MIB: f64 = 1024.0 * 1024.0;

/// Le tampon Lite : 48 Mio au plus (au lieu de 131), 15 à 30 s. Au plafond de
/// débit de la lecture directe (50 Mb/s), les 48 Mio tiennent ~8 s ; un 4K web
/// (15-25 Mb/s) ~16-26 s ; un 1080p (8 Mb/s) les 30 s. Assez pour passer un
/// creux de Wi-Fi, jamais un tiers de la mémoire de l'app. Le démarrage
/// (2,5 s) et la reprise après un arrêt (5 s) restent ceux d'avant.
pub const LITE_EXO_BUFFER: ExoBufferPolicy = ExoBufferPolicy {
    min_buffer_ms: 15_000.0,
    max_buffer_ms: 30_000.0,
    buffer_for_playback_ms: 2_500.0,
    buffer_for_playback_after_rebuffer_ms: 5_000.0,
    target_buffer_bytes: Some(48.0 * MIB),
};

/// Le tampon d'ExoPlayer à poser ; `None` : le natif garde le sien (mode normal, inchangé).
pub fn exo_buffer_policy(tier: LitePlaybackTier) -> Option<ExoBufferPolicy> {
    (tier == LitePlaybackTier::Lite).then_some(LITE_EXO_BUFFER)
}

/// Le plafond de débit de la LECTURE DIRECTE en Lite, en b/s (débit de
/// l'image). Au-delà — un remux UHD (60-100 Mb/s) —, le serveur sert le titre
/// à ce débit, à la définition de l'écran : sur le Wi-Fi d'une box, avec un
/// tampon de 48 Mio, un remux à 80 Mb/s ne tient que 5 s de réserve.
/// Contrepartie assumée : un réencodage d'une source HDR sort en SDR
/// (Jellyfin, mesuré) — seuls les fichiers au-delà du plafond la paient.
pub const LITE_DIRECT_PLAY_MAX_BITRATE: f64 = 50_000_000.0;

/// Ce que le mode Lite change dans la DÉCISION de lecture (`device_playback_verdict`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LitePlaybackPolicy {
    /// Débit d'image au-delà duquel la lecture directe cède la place au serveur, en b/s.
    pub direct_play_max_bitrate: f64,
    /// Le budget de processeur d'un son DÉCODÉ sur l'appareil, en millièmes
    /// d'un cœur de box (A53 à 1,6 GHz) : au-delà, le serveur convertit le son
    /// (`audio_cost.rs`).
    pub audio_decode_budget: f64,
}

/// Le budget du son décodé : 10 % d'un cœur d'A53 (voir `audio_cost.rs`).
pub const LITE_AUDIO_DECODE_BUDGET: f64 = 100.0;

pub fn lite_playback_policy(tier: LitePlaybackTier) -> Option<LitePlaybackPolicy> {
    (tier == LitePlaybackTier::Lite).then_some(LitePlaybackPolicy {
        direct_play_max_bitrate: LITE_DIRECT_PLAY_MAX_BITRATE,
        audio_decode_budget: LITE_AUDIO_DECODE_BUDGET,
    })
}

/// Le moteur d'un flux dont le serveur CONVERTIT le son, en Lite : les sons
/// que la sortie HDMI reçoit tels quels (E-AC3, puis AC3) passent en tête de
/// la liste — Jellyfin encode le premier qu'il a le droit d'encoder. Le
/// téléviseur ou l'ampli décode alors le son converti : rien sur le processeur
/// de la box (un AAC 5.1, premier sinon, s'y décoderait). Sans sortie qui les
/// reçoive : la liste d'avant.
pub fn lite_converted_audio_engine(
    engine: &EngineCapabilities,
    passthrough: &[PassthroughEncoding],
) -> EngineCapabilities {
    let output = [PassthroughEncoding::Eac3, PassthroughEncoding::Ac3]
        .into_iter()
        .find(|codec| passthrough.contains(codec) && engine.audio_codecs.iter().any(|known| known == codec.as_str()));
    match output {
        Some(output) => EngineCapabilities {
            audio_output: Some(output.as_str().to_owned()),
            ..engine.clone()
        },
        None => engine.clone(),
    }
}

/// Les options de mpv qui changent en Lite, posées APRÈS celles d'avant
/// (`MpvOptions.kt`) — noms de propriétés mpv, traversés par chaîne, jamais
/// renommés. Vide en mode normal.
///
/// - `hwdec` : `mediacodec` (zéro copie, `AImageReader` sous `vo=gpu`), puis
///   `mediacodec-copy`. mpv retombe de lui-même sur le décodage LOGICIEL quand
///   aucun ne s'ouvre : c'est la garde (`mpv_decoder_verdict`) qui l'interdit,
///   par `hwdec-current`.
/// - tampons du démuxeur : 32 Mio devant, 8 Mio derrière (au lieu de 64 + 64) —
///   mpv ne lit ici que des flux du serveur, plafonnés à l'écran.
pub fn mpv_option_overrides(tier: LitePlaybackTier) -> Vec<(String, String)> {
    if tier != LitePlaybackTier::Lite {
        return Vec::new();
    }
    vec![
        ("hwdec".to_owned(), "mediacodec,mediacodec-copy".to_owned()),
        ("demuxer-max-bytes".to_owned(), js_number_string(32.0 * MIB)),
        ("demuxer-max-back-bytes".to_owned(), js_number_string(8.0 * MIB)),
    ]
}
