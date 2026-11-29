//! Ce que la porte rend de la machine de l'aperçu (`discovery.*`) : l'état
//! après une suite d'évènements, avec ce qu'on en LIT (échéance, montage,
//! visibilité, lecture) — `previewMachineSelectors.ts` porté ici. Le client
//! (le crochet d'une carte, l'écran Dioxus) n'arme qu'une minuterie, sur
//! `deadline`, et rend un `tick`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::letterbox::{CropGeometry, LetterboxCrop, LetterboxFrame, letterbox_crop};
use super::machine::{next_deadline, reduce};
use super::placement::{PreviewPlacement, PreviewRect, PreviewShape, PreviewViewport, place_preview};
use super::state::{INITIAL_PREVIEW_STATE, PreviewEvent, PreviewPhase, PreviewState};
use super::timing::{PreviewProfile, PreviewTiming, TRAILER_PREVIEW_TIMING, profile_timing};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewIntent")]
pub enum PreviewIntent {
    /// L'état de départ et ses lectures.
    PreviewInitial {},
    /// Les temps du produit (web et bureau).
    PreviewTimingDefault {},
    /// Les temps d'une plateforme au délai choisi par l'utilisateur.
    PreviewTimingFor {
        profile: PreviewProfile,
        #[serde(default, rename = "delayMs")]
        #[ts(type = "unknown")]
        delay_ms: Value,
    },
    /// La place de la mini-carte pour une carte (`placement.rs`).
    PreviewPlace {
        anchor: PreviewRect,
        shape: PreviewShape,
        viewport: PreviewViewport,
        #[serde(default)]
        #[ts(optional = nullable)]
        start: Option<PreviewRect>,
    },
    /// Le rognage d'une bande-annonce à bandes noires incrustées, lu sur sa première image
    /// réduite (`letterbox.rs`).
    PreviewLetterbox {
        frame: LetterboxFrame,
        geometry: CropGeometry,
    },
    /// L'état après ces évènements, pas à pas (le client garde le dernier).
    PreviewReduce {
        #[serde(default)]
        #[ts(optional = nullable, as = "Option<PreviewState>")]
        state: Option<Box<PreviewState>>,
        events: Vec<PreviewEvent>,
        #[serde(default)]
        #[ts(optional = nullable, as = "Option<PreviewTiming>")]
        timing: Option<Box<PreviewTiming>>,
        /// Sans `timing` : ceux de cette plateforme au délai `delayMs`.
        #[serde(default)]
        #[ts(optional = nullable)]
        profile: Option<PreviewProfile>,
        #[serde(default, rename = "delayMs")]
        #[ts(optional, type = "unknown")]
        delay_ms: Option<Value>,
    },
}

/// Un état et ce qu'on en lit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewStep")]
pub struct PreviewStep {
    pub state: PreviewState,
    /// La prochaine échéance à surveiller (ms), `null` : rien à attendre.
    pub deadline: Option<f64>,
    /// La vidéo doit exister (chargée cachée, montrée, ou en fondu de sortie).
    pub mounted: bool,
    /// La mini-carte (ou la zone) se montre.
    pub visible: bool,
    /// La première image de la vidéo est décodée.
    pub video_ready: bool,
    /// La vidéo joue : montrée, ou dans son fondu de sortie.
    pub playing: bool,
    /// Le flux est demandé (ou gardé) : l'aperçu occupe la place unique.
    pub wants_stream: bool,
}

pub fn step_of(state: PreviewState, timing: &PreviewTiming) -> PreviewStep {
    PreviewStep {
        deadline: next_deadline(&state, timing),
        mounted: state.phase.video() || state.exit_until.is_some(),
        visible: state.phase == PreviewPhase::Shown,
        video_ready: state.video_ready,
        playing: state.phase == PreviewPhase::Shown || state.exit_until.is_some(),
        wants_stream: state.phase == PreviewPhase::Fetching || state.phase.video(),
        state,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewAnswer")]
pub enum PreviewAnswer {
    PreviewInitial(PreviewStep),
    PreviewTimingDefault(PreviewTiming),
    PreviewTimingFor(PreviewTiming),
    PreviewReduce(Vec<PreviewStep>),
    PreviewPlace(Option<PreviewPlacement>),
    PreviewLetterbox(LetterboxCrop),
}

pub fn handle(intent: PreviewIntent) -> PreviewAnswer {
    match intent {
        PreviewIntent::PreviewInitial {} => {
            PreviewAnswer::PreviewInitial(step_of(INITIAL_PREVIEW_STATE, &TRAILER_PREVIEW_TIMING))
        }
        PreviewIntent::PreviewTimingDefault {} => PreviewAnswer::PreviewTimingDefault(TRAILER_PREVIEW_TIMING),
        PreviewIntent::PreviewTimingFor { profile, delay_ms } => {
            PreviewAnswer::PreviewTimingFor(profile_timing(profile, &delay_ms))
        }
        PreviewIntent::PreviewPlace {
            anchor,
            shape,
            viewport,
            start,
        } => PreviewAnswer::PreviewPlace(place_preview(anchor, shape, viewport, start)),
        PreviewIntent::PreviewLetterbox { frame, geometry } => {
            PreviewAnswer::PreviewLetterbox(letterbox_crop(&frame, geometry))
        }
        PreviewIntent::PreviewReduce {
            state,
            events,
            timing,
            profile,
            delay_ms,
        } => {
            let timing = timing
                .map(|timing| *timing)
                .or_else(|| profile.map(|profile| profile_timing(profile, &delay_ms.unwrap_or(Value::Null))))
                .unwrap_or_default();
            let mut state = state.map(|state| *state).unwrap_or_default();
            let steps = events
                .iter()
                .map(|event| {
                    state = reduce(&state, event, &timing);
                    step_of(state.clone(), &timing)
                })
                .collect();
            PreviewAnswer::PreviewReduce(steps)
        }
    }
}
