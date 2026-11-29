//! L'ÉTAT du rapporteur — ce que `usePlaybackReporting` tenait dans ses `ref`
//! React et `playbackOutbox` dans ses variables de module : la lecture en
//! cours, son battement, la file persistée.
//!
//! Tout ici est SYNCHRONE : une transition change l'état d'un trait et rend ce
//! qu'il reste à faire sur le réseau (`run.rs`). Aucun emprunt ne traverse
//! donc un `.await`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::{
    OutboxFlushResult, PlaybackOutbox, TrackingChannelEdge, TrackingPlayMethod, TrackingPlaybackEvent,
    TrackingPlaybackState, TrackingPositionUpdate, TrackingProgressBody, TrackingReporterState, TrackingStartBody,
    apply_position, channel_edge, play_method, progress_body, start_body, start_position, state_from_refs,
};
use crate::host::TaskHandle;
use crate::host::sync::{SlotReceiver, SlotSender};

/// Ce qu'un lecteur dit de sa lecture — les propriétés de `usePlaybackReporting`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackingPlaybackProps {
    #[serde(default)]
    #[ts(optional = nullable)]
    pub item_id: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub media_source_id: Option<String>,
    pub is_direct_play: bool,
    /// Remux : l'image copiée, le son seul converti.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub is_direct_stream: Option<bool>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub play_session_id: Option<String>,
    pub audio_stream_index: f64,
    /// `null` : aucun sous-titre.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub subtitle_stream_index: Option<f64>,
    /// Rapports « bords » (fichier local en mode économie) : le début et la
    /// fin, RIEN entre les deux — ni battement, ni rapport de saut. C'est le
    /// client qui le sait (`localPlayback && localReportMode() === "edges"`).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub edges_only: Option<bool>,
}

/// Ce qu'un changement de description laisse à faire.
#[derive(Default)]
pub(super) struct DescribeEffects {
    /// Le titre a changé en pleine lecture : l'ancienne s'arrête.
    pub item_changed: bool,
    /// L'encodage à arrêter, et l'arrêt à rapporter (`None` : rien ne part).
    pub kill: Option<String>,
    pub stop: Option<TrackingPlaybackState>,
    /// Les pistes ont changé pendant la lecture : un bord pour le canal.
    pub tracks_edge: Option<TrackingChannelEdge>,
    /// Ce dont le battement dépend a changé : il repart de maintenant.
    pub heartbeat_reset: bool,
}

/// Ce qu'un arrêt laisse à faire.
pub(super) struct StopEffects {
    pub kill: Option<String>,
    pub stop: Option<TrackingPlaybackState>,
}

/// L'état du rapporteur de lecture : une case du cœur (`context.with_state`).
pub struct TrackingReporter {
    refs: TrackingReporterState,
    edges_only: bool,
    started: bool,
    /// Le dernier `position` : c'est de là qu'on lit un saut.
    last_update_at: f64,
    pub(super) heartbeat: Option<TaskHandle>,
    /// La file est facultative, comme dans le TypeScript : seul l'hôte qui la
    /// demande (la TV, aujourd'hui) l'utilise.
    pub(super) outbox_enabled: bool,
    pub(super) outbox: PlaybackOutbox,
    /// Le dernier geste sur la file : le suivant attend qu'il ait fini.
    pub(super) outbox_turn: Option<SlotReceiver<()>>,
    pub(super) flushing: bool,
    pub(super) flush_waiters: Vec<SlotSender<OutboxFlushResult>>,
}

impl Default for TrackingReporter {
    fn default() -> Self {
        Self {
            refs: refs_of(&TrackingPlaybackProps::default(), 0.0, false),
            edges_only: false,
            started: false,
            last_update_at: 0.0,
            heartbeat: None,
            outbox_enabled: false,
            outbox: PlaybackOutbox::new(),
            outbox_turn: None,
            flushing: false,
            flush_waiters: Vec::new(),
        }
    }
}

fn refs_of(props: &TrackingPlaybackProps, position: f64, paused: bool) -> TrackingReporterState {
    TrackingReporterState {
        item_id: props.item_id.clone(),
        media_source_id: props.media_source_id.clone(),
        play_session_id: props.play_session_id.clone(),
        play_method: play_method(props.is_direct_play, props.is_direct_stream),
        audio_stream_index: props.audio_stream_index,
        subtitle_stream_index: props.subtitle_stream_index,
        position,
        paused,
    }
}

/// Ce dont le corps d'un battement dépend, hors position.
type BeatKey<'a> = (
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a str>,
    TrackingPlayMethod,
    f64,
    Option<f64>,
);

fn beat_key(refs: &TrackingReporterState) -> BeatKey<'_> {
    (
        refs.item_id.as_deref(),
        refs.media_source_id.as_deref(),
        refs.play_session_id.as_deref(),
        refs.play_method,
        refs.audio_stream_index,
        refs.subtitle_stream_index,
    )
}

impl TrackingReporter {
    /// Le battement doit-il tourner ? Jamais avant le début, ni en mode « bords ».
    pub(super) fn wants_heartbeat(&self) -> bool {
        self.started && !self.edges_only
    }

    /// La session de lecture en cours (celle du transcodage à arrêter).
    pub(super) fn play_session_id(&self) -> Option<String> {
        self.refs.play_session_id.clone()
    }

    /// Le lecteur se décrit (au montage, puis à chaque changement). Un titre
    /// qui change EN PLEINE LECTURE arrête l'ancienne.
    ///
    /// ⚠️ Porté tel quel : l'arrêt de l'ancienne lecture porte la position de
    /// l'ancienne, mais la session et les pistes des NOUVELLES propriétés
    /// (les `ref` React sont déjà à jour quand l'effet passe), et son
    /// `mediaSourceId` est l'identifiant de l'ancien titre. Sans nouveau
    /// titre, aucun arrêt ne part — la lecture est pourtant tenue pour finie.
    pub(super) fn describe(&mut self, props: &TrackingPlaybackProps) -> DescribeEffects {
        let mut next = refs_of(props, self.refs.position, self.refs.paused);
        let edges_only = props.edges_only == Some(true);
        let mut effects = DescribeEffects {
            heartbeat_reset: beat_key(&next) != beat_key(&self.refs) || edges_only != self.edges_only,
            ..DescribeEffects::default()
        };
        let previous_item = self.refs.item_id.clone().filter(|id| !id.is_empty());
        if let Some(previous_item) = previous_item
            && self.started
            && next.item_id.as_deref() != Some(previous_item.as_str())
        {
            effects.item_changed = true;
            effects.kill = next.play_session_id.clone();
            effects.stop = state_from_refs(&next).map(|state| TrackingPlaybackState {
                item_id: previous_item.clone(),
                media_source_id: Some(previous_item),
                ..state
            });
            self.started = false;
            next.position = 0.0;
        }
        let tracks_changed = next.audio_stream_index != self.refs.audio_stream_index
            || next.subtitle_stream_index != self.refs.subtitle_stream_index;
        if self.started && tracks_changed {
            effects.tracks_edge = channel_edge(&next, TrackingPlaybackEvent::Tracks);
        }
        self.refs = next;
        self.edges_only = edges_only;
        effects
    }

    /// La lecture commence : le corps de `/Sessions/Playing`. `None` sans
    /// titre, ou si elle a déjà commencé (rien ne part deux fois).
    pub(super) fn start(&mut self, initial_position_seconds: Option<f64>) -> Option<TrackingStartBody> {
        if self.started {
            return None;
        }
        let position = start_position(self.refs.position, initial_position_seconds);
        let body = start_body(&TrackingReporterState {
            position,
            ..self.refs.clone()
        })?;
        self.started = true;
        self.refs.position = position;
        self.last_update_at = 0.0;
        Some(body)
    }

    /// Nouvelle position du lecteur (`apply_position`).
    pub(super) fn position(&mut self, seconds: f64, is_paused: bool, now_ms: f64) -> TrackingPositionUpdate {
        apply_position(
            &mut self.refs,
            &mut self.last_update_at,
            self.started,
            seconds,
            is_paused,
            now_ms,
        )
    }

    /// Un saut : la position est prise, et le rapport part aussitôt — sauf en
    /// mode « bords ». Rend le corps à poster (`None` : rien), et s'il faut
    /// relancer le battement.
    pub(super) fn seek(&mut self, seconds: f64, is_paused: bool, now_ms: f64) -> (Option<TrackingProgressBody>, bool) {
        self.refs.position = seconds;
        self.refs.paused = is_paused;
        self.last_update_at = now_ms;
        if self.edges_only {
            return (None, false);
        }
        (self.progress(), true)
    }

    /// Le corps d'un battement ; `None` avant le début ou sans titre.
    pub(super) fn progress(&self) -> Option<TrackingProgressBody> {
        if !self.started {
            return None;
        }
        progress_body(&self.refs)
    }

    /// La lecture s'arrête. L'encodage est arrêté même si elle n'avait pas
    /// commencé (ffmpeg tourne dès la requête de flux) ; l'arrêt, lui, ne se
    /// rapporte que pour une lecture commencée. La position est gardée.
    pub(super) fn stop(&mut self) -> StopEffects {
        let kill = self.refs.play_session_id.clone();
        let stop = state_from_refs(&self.refs).filter(|_| self.started);
        if stop.is_some() {
            self.started = false;
        }
        StopEffects { kill, stop }
    }
}
