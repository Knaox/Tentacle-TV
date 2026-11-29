//! Les droits de LECTURE d'un compte (docs/DROITS-UTILISATEURS.md § 9.2) — la
//! politique Jellyfin fait foi, le SERVEUR Tentacle les rend tels qu'ils
//! valent pour UN client (`GET /api/playback/rights`, capacité
//! `playback.rights`) et les applique dans son proxy.
//!
//! Portage à l'identique des types et du jugement de `playbackRights.ts`
//! (shared). Ce que Jellyfin 10.11 fait seul (mesuré, source relue) : rien sur
//! la lecture elle-même ; une conversion offerte par `PlaybackInfo` dès qu'UN
//! des trois droits de conversion reste ; au flux, l'image et le son COPIÉS de
//! force pour un jeton de compte sans le droit, rien du tout derrière une clé
//! d'API ; le plafond de débit des clients distants jugé sur l'adresse qui lui
//! parle — celle de Tentacle derrière son proxy, donc jamais.
//!
//! Une seule règle dit ce qu'une URL de flux demande au serveur
//! (`stream_conversions`) et si le compte le permet (`playback_refusal`). Elle
//! penche vers la COPIE quand elle ne sait pas. ⚠️ Les noms traversent le
//! réseau : ils ne se renomment jamais.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackRights {
    /// Lire un média de la bibliothèque (`EnableMediaPlayback`).
    pub media_playback: bool,
    /// Réencoder l'image (`EnableVideoPlaybackTranscoding`).
    pub video_transcoding: bool,
    /// Convertir le son (`EnableAudioPlaybackTranscoding`).
    pub audio_transcoding: bool,
    /// Changer de conteneur sans rien réencoder (`EnablePlaybackRemuxing`).
    pub remuxing: bool,
    /// Le plafond de débit de CE client en bits/s (distant et limité), `null` : aucun.
    pub max_bitrate: Option<f64>,
}

/// Ce que vaut un compte face à un serveur qui ne déclare rien : tout, comme avant.
pub const FULL_PLAYBACK_RIGHTS: PlaybackRights = PlaybackRights {
    media_playback: true,
    video_transcoding: true,
    audio_transcoding: true,
    remuxing: true,
    max_bitrate: None,
};

/// Les refus (403, corps `{ code }`), du proxy comme des lecteurs.
pub const PLAYBACK_REFUSALS: [&str; 2] = ["playback_not_allowed", "conversion_not_allowed"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum PlaybackRefusal {
    #[serde(rename = "playback_not_allowed")]
    PlaybackNotAllowed,
    #[serde(rename = "conversion_not_allowed")]
    ConversionNotAllowed,
}

/// Cette valeur (le `code` d'un corps de réponse) est-elle un refus de lecture ?
pub fn is_playback_refusal(value: &Value) -> bool {
    value.as_str().is_some_and(|code| PLAYBACK_REFUSALS.contains(&code))
}

/// Ce qu'une lecture fait faire au serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StreamConversions {
    pub video: bool,
    pub audio: bool,
    /// Un autre conteneur que le fichier (HLS, `stream.mp4`…).
    pub container: bool,
}

pub const NO_CONVERSION: StreamConversions = StreamConversions {
    video: false,
    audio: false,
    container: false,
};

/// `Index` d'une piste : absent, `null`, ou un nombre — JavaScript ne les
/// confond pas (`undefined === null` est faux), et le choix de la piste son
/// en dépend.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RightsStreamIndex {
    #[default]
    Absent,
    Null,
    Number(f64),
}

impl<'de> Deserialize<'de> for RightsStreamIndex {
    /// Un champ présent : `null` ou un nombre (absent, c'est le défaut qui parle).
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<f64>::deserialize(deserializer).map(|index| index.map_or(Self::Null, Self::Number))
    }
}

impl Serialize for RightsStreamIndex {
    /// `null` ou le nombre ; ABSENT ne s'écrit pas : son champ est sauté (`is_absent`).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Absent | Self::Null => serializer.serialize_none(),
            Self::Number(index) => serializer.serialize_f64(*index),
        }
    }
}

impl RightsStreamIndex {
    pub fn is_absent(&self) -> bool {
        matches!(self, Self::Absent)
    }
}

/// Une piste, telle que Jellyfin la décrit (`MediaStreams` : `ConversionStream`
/// d'origine, et ce que l'échelle de qualité lit d'un `MediaStream`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct RightsStream {
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    #[ts(optional, type = "number | null")]
    #[serde(skip_serializing_if = "RightsStreamIndex::is_absent")]
    pub index: RightsStreamIndex,
    pub codec: Option<String>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub bit_rate: Option<f64>,
    pub channels: Option<f64>,
    pub real_frame_rate: Option<f64>,
    pub average_frame_rate: Option<f64>,
}

/// La source lue (`MediaSources[i]` : `ConversionSource` d'origine, et ce que
/// les droits lisent d'un `MediaSource`). ⚠️ La casse diffère entre les deux
/// débits : `Bitrate` ici, `BitRate` sur une piste — c'est l'API de Jellyfin.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct RightsSource {
    pub bitrate: Option<f64>,
    pub media_streams: Option<Vec<RightsStream>>,
    pub default_audio_stream_index: Option<f64>,
}

impl RightsSource {
    /// `source?.MediaStreams ?? []`.
    pub(super) fn streams(source: Option<&Self>) -> &[RightsStream] {
        source
            .and_then(|source| source.media_streams.as_deref())
            .unwrap_or_default()
    }

    /// La première piste vidéo (`MediaStreams.find((s) => s.Type === "Video")`).
    pub(super) fn video(source: Option<&Self>) -> Option<&RightsStream> {
        Self::streams(source)
            .iter()
            .find(|stream| stream.kind.as_deref() == Some("Video"))
    }
}

/// Le refus que mérite cette lecture, ou `None` : permise. `conversions`
/// `None` : rien à juger que la lecture.
pub fn playback_refusal(rights: &PlaybackRights, conversions: Option<&StreamConversions>) -> Option<PlaybackRefusal> {
    if !rights.media_playback {
        return Some(PlaybackRefusal::PlaybackNotAllowed);
    }
    let conversions = conversions?;
    let refused = (conversions.video && !rights.video_transcoding)
        || (conversions.audio && !rights.audio_transcoding)
        || (conversions.container && !conversions.video && !conversions.audio && !rights.remuxing);
    refused.then_some(PlaybackRefusal::ConversionNotAllowed)
}

/// Le compte peut-il demander un PALIER (une image réencodée à un débit choisi) ?
pub fn may_request_quality_tier(rights: &PlaybackRights) -> bool {
    rights.media_playback && rights.video_transcoding
}
