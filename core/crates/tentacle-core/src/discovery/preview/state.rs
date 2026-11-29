//! L'ÉTAT et les ÉVÈNEMENTS de la machine de l'aperçu — portage de
//! `previewMachineTypes.ts` (mêmes noms de champs : ils traversent la porte).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewPhase")]
pub enum PreviewPhase {
    Idle,
    Intent,
    Fetching,
    Buffering,
    Ready,
    Shown,
    Ended,
    Failed,
}

impl PreviewPhase {
    /// Un aperçu EN COURS : un survol perdu ou un blocage l'interrompt.
    pub fn active(self) -> bool {
        matches!(
            self,
            Self::Intent | Self::Fetching | Self::Buffering | Self::Ready | Self::Shown
        )
    }

    /// La vidéo existe (cachée puis montrée).
    pub fn video(self) -> bool {
        matches!(self, Self::Buffering | Self::Ready | Self::Shown)
    }
}

/// Pourquoi un aperçu n'a pas abouti.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewFailure")]
pub enum PreviewFailure {
    Missing,
    Video,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewState")]
pub struct PreviewState {
    pub phase: PreviewPhase,
    pub hovered: bool,
    pub blocked: bool,
    pub since: Option<f64>,
    pub still_since: Option<f64>,
    pub ready_by: Option<f64>,
    pub video_ready: bool,
    pub video_fragment: bool,
    pub still_ready: bool,
    pub exit_until: Option<f64>,
    pub resumable: bool,
    pub cycle: f64,
    pub failure: Option<PreviewFailure>,
    pub retry_at: Option<f64>,
    pub retries: f64,
    pub attempt: f64,
}

/// `INITIAL_TRAILER_PREVIEW_STATE`.
pub const INITIAL_PREVIEW_STATE: PreviewState = PreviewState {
    phase: PreviewPhase::Idle,
    hovered: false,
    blocked: false,
    since: None,
    still_since: None,
    ready_by: None,
    video_ready: false,
    video_fragment: false,
    still_ready: false,
    exit_until: None,
    resumable: false,
    cycle: 0.0,
    failure: None,
    retry_at: None,
    retries: 0.0,
    attempt: 0.0,
};

impl Default for PreviewState {
    fn default() -> Self {
        INITIAL_PREVIEW_STATE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewEvent")]
pub enum PreviewEvent {
    Hover {
        at: f64,
    },
    Unhover {
        at: f64,
    },
    /// Le pointeur a bougé (au-delà du seuil), ou la molette a tourné.
    Move {
        at: f64,
    },
    Block {
        at: f64,
    },
    Unblock {
        at: f64,
    },
    /// Une échéance est peut-être passée.
    Tick {
        at: f64,
    },
    StreamFound {
        at: f64,
    },
    StreamMissing {
        at: f64,
    },
    /// Refus passager : redemander à `retryAt` si le survol tient.
    StreamRetry {
        at: f64,
        #[serde(rename = "retryAt")]
        retry_at: f64,
    },
    VideoReady {
        at: f64,
    },
    StillReady {
        at: f64,
    },
    VideoFragment {
        at: f64,
    },
    VideoFailed {
        at: f64,
    },
    VideoEnded {
        at: f64,
    },
    /// Un autre aperçu a pris la place.
    Preempted {
        at: f64,
    },
    /// La carte montre un AUTRE titre sous le même survol.
    Restart {
        at: f64,
    },
}

impl PreviewEvent {
    pub fn at(&self) -> f64 {
        match *self {
            Self::Hover { at }
            | Self::Unhover { at }
            | Self::Move { at }
            | Self::Block { at }
            | Self::Unblock { at }
            | Self::Tick { at }
            | Self::StreamFound { at }
            | Self::StreamMissing { at }
            | Self::StreamRetry { at, .. }
            | Self::VideoReady { at }
            | Self::StillReady { at }
            | Self::VideoFragment { at }
            | Self::VideoFailed { at }
            | Self::VideoEnded { at }
            | Self::Preempted { at }
            | Self::Restart { at } => at,
        }
    }
}
