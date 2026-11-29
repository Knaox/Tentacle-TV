//! Sur la porte : OUVRIR la lecture d'un titre — le profil d'appareil (mpv,
//! navigateur d'après sa sonde, ou donné), la négociation avec Jellyfin,
//! l'adresse du flux fabriquée par le moteur, le verdict.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::open::{
    BuiltStream, BuiltStreamInput, PlaybackOpenInput, PlaybackOpenOutcome, PlaybackVerdict, PlaybackVerdictInput,
    evaluate_playback, open_built_stream, open_playback,
};
use crate::playback::profile::{
    BrowserProbeQuestion, PlaybackProfileRequest, browser_probe_questions, device_profile_json,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackOpenIntent {
    /// Les questions à poser au navigateur (`canPlayType`, `isTypeSupported`),
    /// dans l'ordre où le profil attend les réponses.
    #[serde(rename = "browserProbeQuestions")]
    BrowserProbeQuestions {},
    /// Le profil d'appareil que la lecture enverra (diagnostic, Cast).
    #[serde(rename = "playbackDeviceProfile", rename_all = "camelCase")]
    DeviceProfile {
        profile: PlaybackProfileRequest,
        #[serde(default)]
        #[ts(optional = nullable)]
        max_bitrate: Option<f64>,
    },
    /// Ouvre (ou renégocie) la lecture. Refus : `invalid_item_id`,
    /// `no_session`, `no_server` ; un échec de Jellyfin est une réponse
    /// (`failed`), que l'écran dit.
    #[serde(rename = "openPlayback")]
    OpenPlayback(Box<PlaybackOpenInput>),
    /// Le verdict d'une source déjà négociée.
    #[serde(rename = "playbackVerdict")]
    PlaybackVerdict(Box<PlaybackVerdictInput>),
    /// Un lecteur qui fabrique son adresse (Apple TV) : la négociation, puis
    /// l'adresse bâtie ici et jugée par les droits. `null` : aucune source.
    #[serde(rename = "openBuiltStream")]
    OpenBuiltStream(Box<BuiltStreamInput>),
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackOpenAnswer {
    #[serde(rename = "browserProbeQuestions")]
    BrowserProbeQuestions(Vec<BrowserProbeQuestion>),
    #[serde(rename = "playbackDeviceProfile")]
    DeviceProfile(#[ts(type = "unknown")] Value),
    #[serde(rename = "openPlayback")]
    OpenPlayback(PlaybackOpenOutcome),
    #[serde(rename = "playbackVerdict")]
    PlaybackVerdict(PlaybackVerdict),
    #[serde(rename = "openBuiltStream")]
    OpenBuiltStream(Option<BuiltStream>),
}

pub async fn handle(context: &CoreContext, intent: PlaybackOpenIntent) -> Result<PlaybackOpenAnswer, Refusal> {
    Ok(match intent {
        PlaybackOpenIntent::BrowserProbeQuestions {} => {
            PlaybackOpenAnswer::BrowserProbeQuestions(browser_probe_questions())
        }
        PlaybackOpenIntent::DeviceProfile { profile, max_bitrate } => {
            PlaybackOpenAnswer::DeviceProfile(device_profile_json(&profile, max_bitrate))
        }
        PlaybackOpenIntent::OpenPlayback(input) => {
            PlaybackOpenAnswer::OpenPlayback(open_playback(context, *input).await?)
        }
        PlaybackOpenIntent::PlaybackVerdict(input) => PlaybackOpenAnswer::PlaybackVerdict(evaluate_playback(&input)),
        PlaybackOpenIntent::OpenBuiltStream(input) => {
            PlaybackOpenAnswer::OpenBuiltStream(open_built_stream(context, *input).await?)
        }
    })
}
