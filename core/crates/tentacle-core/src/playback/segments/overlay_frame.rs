//! La même forme d'entrée pour le candidat ET l'éligibilité — décrite une fois.
//!
//! Portage à l'identique de `buildFrameInput` (`overlayFrame.ts`, api-client) :
//! ce que la coquille de lecture tire de ce que le lecteur lui donne, à
//! chaque cadre.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings::PlaybackSettings;
use super::skip_candidate::SkipCandidateInput;
use super::types::ResolvedSegment;
use crate::playback::js_number::js_round;

/// Ce que `buildFrameInput` lit de l'entrée de la coquille de lecture
/// (`PlaybackOverlayInput`, `playbackOverlay.types.ts`) — rien d'autre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OverlayFrameInput {
    pub segments: Vec<ResolvedSegment>,
    /// Position AFFICHÉE par le lecteur, offsets de flux déjà appliqués.
    pub position_seconds: f64,
    pub has_started: bool,
    pub is_episode: bool,
    pub has_next_episode: bool,
    /// Une séance Watch Together est active sur CE média.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub group_session: Option<bool>,
    /// En séance : la salle n'est pas « tous prêts ». Ne vaut qu'avec `groupSession`.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub group_skip_held: Option<bool>,
}

pub fn build_frame_input(player: &OverlayFrameInput, settings: &PlaybackSettings) -> SkipCandidateInput {
    SkipCandidateInput {
        segments: player.segments.clone(),
        position_ms: js_round(player.position_seconds * 1000.0),
        has_started: player.has_started,
        is_episode: player.is_episode,
        has_next_episode: player.has_next_episode,
        settings: settings.clone(),
        // Watch Together : rien ne se saute avant « tous prêts ».
        group_hold: Some(player.group_session == Some(true) && player.group_skip_held == Some(true)),
    }
}
