//! Ce qu'on demande pour ouvrir la lecture d'un titre, et ce que le moteur rend.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::native::NativeStreamOptions;
use super::verdict::PlaybackVerdict;
use crate::playback::device::{PlaybackRefusal, PlaybackRights};
use crate::playback::profile::PlaybackProfileRequest;

/// Ouvrir (ou renégocier) la lecture d'un titre — `POST /Items/{id}/PlaybackInfo`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOpenInput {
    pub item_id: String,
    /// Qui lit : le profil d'appareil en découle.
    pub profile: PlaybackProfileRequest,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub media_source_id: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub audio_stream_index: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub subtitle_stream_index: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub start_time_ticks: Option<f64>,
    /// Le débit d'un palier de qualité (« Originale » : absent).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub max_streaming_bitrate: Option<f64>,
    /// La largeur d'un palier (`MaxWidth` de Jellyfin ; le mobile l'envoie).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub max_width: Option<f64>,
    /// La définition d'un palier (`MaxHeight` de Jellyfin).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub max_height: Option<f64>,
    /// Faire choisir la piste audio par le serveur (un navigateur sans
    /// `audioTracks`) : aucune lecture directe déclarée.
    #[serde(default)]
    pub force_transcode: bool,
    /// Relance n° N : l'adresse directe change, sinon le lecteur ne recharge rien.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub restart: Option<f64>,
    /// Les droits de lecture du compte pour cet appareil ; absents : non jugés.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub rights: Option<PlaybackRights>,
    /// Un lecteur natif (mobile) : ce qu'il demande de plus à l'adresse d'une conversion.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub native: Option<NativeStreamOptions>,
}

/// La lecture négociée.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOpening {
    /// L'adresse du flux, FABRIQUÉE par le moteur. ⚠️ Elle porte le jeton
    /// quand le lecteur ne peut pas poser d'en-tête : jamais journalisée.
    pub stream_url: String,
    pub play_session_id: Option<String>,
    /// La source choisie par Jellyfin (`MediaSources[0]`), telle quelle.
    #[ts(type = "unknown")]
    pub media_source: Value,
    pub media_source_id: Option<String>,
    /// Le fichier tel quel, sans conversion.
    pub is_direct_play: bool,
    /// Un remux (image copiée, son converti) est possible.
    pub is_direct_stream: bool,
    /// Le décalage d'un transcodage commencé plus loin, en secondes (la
    /// position du lecteur part de 0 à cet endroit).
    pub stream_offset: f64,
    /// Le départ que Jellyfin a RÉELLEMENT posé dans la conversion (secondes ;
    /// 0 en lecture directe) — celui que le mobile retranche.
    pub transcode_start_seconds: f64,
    pub verdict: PlaybackVerdict,
    /// Le débit demandé à Jellyfin (palier, sinon plafond du compte, sinon du
    /// profil) : sa limite Internet s'y lit.
    pub requested_bps: Option<f64>,
    /// L'adresse part chez Jellyfin en direct, ou par le relais du serveur.
    pub transport: PlaybackTransport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackTransport {
    Direct,
    Proxy,
}

/// Pourquoi la lecture ne s'ouvre pas — l'écran le DIT au lieu d'attendre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "from", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlaybackOpenFailure {
    /// Le compte n'a pas le droit (lecture, ou conversion nécessaire).
    Refusal { refusal: PlaybackRefusal },
    /// Jellyfin n'a rendu aucune source lisible (`ErrorCode` de sa réponse).
    NoMediaSource { jellyfin_error_code: Option<String> },
    /// La requête elle-même a échoué ; `status` : la réponse HTTP s'il y en a une.
    Request { status: Option<u16> },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "outcome", rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackOpenOutcome {
    Opened(Box<PlaybackOpening>),
    Failed(PlaybackOpenFailure),
}
