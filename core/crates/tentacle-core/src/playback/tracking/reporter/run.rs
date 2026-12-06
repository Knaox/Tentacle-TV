//! Les GESTES du rapporteur : ce que `usePlaybackReporting` faisait quand un
//! lecteur l'appelait — `reportStart`, `updatePosition`, `reportSeek`,
//! `reportStop` — et son battement (`setInterval`).
//!
//! Chaque geste change l'état d'un trait (`state.rs`), PUIS parle au réseau :
//! un geste arrivé pendant l'envoi d'un autre voit déjà l'état à jour. Un
//! envoi raté ne casse rien : le geste répond quand même, et dit ce qui est
//! parti.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::{REPORT_INTERVAL_MS, TrackingChannelEdge, TrackingPlaybackState, TrackingPositionUpdate};
use super::outbox_sync::{note_live, report_stopped};
use super::send::{PLAYING_PATH, PROGRESS_PATH, ahead_of, kill_encoding, session_post};
use super::state::{TrackingPlaybackProps, TrackingReporter};
use crate::context::CoreContext;

/// Ce qu'un arrêt a donné.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrackingStopOutcome {
    /// Un arrêt est parti (la lecture avait commencé).
    pub reported: bool,
    /// Jellyfin l'a pris ; sinon il attend dans la file, si elle est active.
    pub taken: bool,
}

/// Ce qu'une description du lecteur a changé.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackingDescribeOutcome {
    /// Le titre a changé en pleine lecture : ce qu'a donné l'arrêt de
    /// l'ancienne. `null` : pas de changement de titre.
    pub previous_stop: Option<TrackingStopOutcome>,
    /// Les pistes ont changé pendant la lecture : un bord que l'hôte porte
    /// sur le canal de session s'il le tient. Sans canal, le prochain
    /// battement le dit.
    pub tracks_edge: Option<TrackingChannelEdge>,
}

/// Ce qu'un début de lecture a donné.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackingStartOutcome {
    /// Faux : pas de titre, ou la lecture avait déjà commencé (rien n'est parti).
    pub started: bool,
    pub taken: bool,
    /// Ce que la description jointe a changé, s'il y en avait une.
    pub described: Option<TrackingDescribeOutcome>,
}

/// Ce qu'un saut a donné.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrackingSeekOutcome {
    /// Un rapport de position est parti aussitôt.
    pub sent: bool,
    pub taken: bool,
}

/// Relance le battement à partir de maintenant, ou l'éteint s'il n'a plus lieu
/// d'être (`resetInterval`).
fn reset_heartbeat(context: &CoreContext) {
    let (previous, wanted) =
        context.with_state(|reporter: &mut TrackingReporter| (reporter.heartbeat.take(), reporter.wants_heartbeat()));
    if let Some(previous) = previous {
        previous.cancel();
    }
    if !wanted {
        return;
    }
    let beat = context.clone();
    // Le battement est une grille : un envoi lent ne décale pas le suivant.
    let handle = context.timers.every(REPORT_INTERVAL_MS as u64, move || {
        let context = beat.clone();
        beat.tasks.spawn(async move {
            send_progress(&context).await;
        });
    });
    context.with_state(|reporter: &mut TrackingReporter| reporter.heartbeat = Some(handle));
}

/// Un battement : la position courante, si une lecture est en cours.
async fn send_progress(context: &CoreContext) -> bool {
    let Some(body) = context.read_state(TrackingReporter::progress) else {
        return false;
    };
    session_post(context, PROGRESS_PATH, &body).await
}

/// Arrête un encodage et rapporte un arrêt, l'encodage d'abord — sans que
/// l'arrêt l'attende.
async fn kill_and_stop(
    context: &CoreContext,
    kill: Option<String>,
    stop: Option<TrackingPlaybackState>,
) -> TrackingStopOutcome {
    let killer = context.clone();
    let side = Box::pin(async move {
        kill_encoding(&killer, kill.as_deref()).await;
    });
    let main = async {
        match stop {
            Some(state) => TrackingStopOutcome {
                reported: true,
                taken: report_stopped(context, state).await,
            },
            None => TrackingStopOutcome::default(),
        }
    };
    let (outcome, rest) = ahead_of(side, main).await;
    if let Some(rest) = rest {
        context.tasks.spawn(rest);
    }
    // L'arrêt est chez Jellyfin : « Reprendre » se relit APRÈS lui (retours du 06/12).
    if outcome.taken {
        crate::library::live::gesture::tell_stop(context);
    }
    outcome
}

/// Le lecteur se décrit : au montage, puis à chaque changement de ses
/// propriétés. Un titre qui change en pleine lecture arrête l'ancienne.
pub async fn describe(context: &CoreContext, props: &TrackingPlaybackProps) -> TrackingDescribeOutcome {
    let effects = context.with_state(|reporter: &mut TrackingReporter| reporter.describe(props));
    if effects.heartbeat_reset {
        reset_heartbeat(context);
    }
    let previous_stop = if effects.item_changed {
        Some(kill_and_stop(context, effects.kill, effects.stop).await)
    } else {
        None
    };
    TrackingDescribeOutcome {
        previous_stop,
        tracks_edge: effects.tracks_edge,
    }
}

/// La lecture commence : `/Sessions/Playing`, puis le battement.
pub async fn start(
    context: &CoreContext,
    props: Option<&TrackingPlaybackProps>,
    initial_position_seconds: Option<f64>,
) -> TrackingStartOutcome {
    let described = match props {
        Some(props) => Some(describe(context, props).await),
        None => None,
    };
    let body = context.with_state(|reporter: &mut TrackingReporter| reporter.start(initial_position_seconds));
    let Some(body) = body else {
        return TrackingStartOutcome {
            described,
            ..TrackingStartOutcome::default()
        };
    };
    // Le battement compte à partir du début, pas de la réponse de Jellyfin.
    reset_heartbeat(context);
    TrackingStartOutcome {
        started: true,
        taken: session_post(context, PLAYING_PATH, &body).await,
        described,
    }
}

/// Nouvelle position du lecteur. Rien ne part vers Jellyfin : le prochain
/// battement la porte. La file persistée, elle, la note — à chaque bord,
/// sinon au fil de l'eau. Le bord rendu est pour le canal de session.
pub async fn position(context: &CoreContext, seconds: f64, is_paused: bool) -> TrackingPositionUpdate {
    let now_ms = context.now_ms() as f64;
    let update = context.with_state(|reporter: &mut TrackingReporter| reporter.position(seconds, is_paused, now_ms));
    if let Some(state) = &update.live {
        note_live(context, state.clone(), update.edge.is_some(), now_ms).await;
    }
    update
}

/// Un saut : le rapport part aussitôt, et le battement repart de maintenant.
pub async fn seek(context: &CoreContext, seconds: f64, is_paused: bool) -> TrackingSeekOutcome {
    let now_ms = context.now_ms() as f64;
    let (body, restart) =
        context.with_state(|reporter: &mut TrackingReporter| reporter.seek(seconds, is_paused, now_ms));
    if restart {
        reset_heartbeat(context);
    }
    match body {
        Some(body) => TrackingSeekOutcome {
            sent: true,
            taken: session_post(context, PROGRESS_PATH, &body).await,
        },
        None => TrackingSeekOutcome::default(),
    }
}

/// La lecture s'arrête : plus de battement, l'encodage arrêté, l'arrêt
/// rapporté (noté dans la file avant l'envoi, retiré une fois pris).
pub async fn stop(context: &CoreContext) -> TrackingStopOutcome {
    let effects = context.with_state(|reporter: &mut TrackingReporter| reporter.stop());
    reset_heartbeat(context);
    kill_and_stop(context, effects.kill, effects.stop).await
}

/// Arrête le transcodage de la lecture en cours, ou celui qu'on nomme (un
/// saut en mode transcodé en relance un autre).
pub async fn kill_transcode(context: &CoreContext, play_session_id: Option<&str>) -> bool {
    let current = context.read_state(TrackingReporter::play_session_id);
    kill_encoding(context, play_session_id.or(current.as_deref())).await
}
