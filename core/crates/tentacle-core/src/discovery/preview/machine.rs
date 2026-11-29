//! LA MACHINE de l'aperçu de bande-annonce au survol ou au focus — un
//! réducteur PUR : le temps n'y entre que par les évènements (`at`, ms), et ce
//! qui doit arriver plus tard se lit dans `next_deadline`. Portage à
//! l'identique de `packages/shared/src/trailers/preview/previewMachine.ts`
//! (le schéma des phases et ses raisons y sont écrits), prouvé par la parité
//! (`core/parity/discovery/previewReduce.cases.json`).

use super::state::{PreviewEvent, PreviewFailure, PreviewPhase, PreviewState};
use super::timing::PreviewTiming;

fn reveal_at(state: &PreviewState, timing: &PreviewTiming) -> f64 {
    state.since.unwrap_or(0.0) + timing.reveal_ms
}

/// La demande part quand le survol a duré `intent_ms` ET que le pointeur est arrêté depuis `intent_still_ms`.
fn intent_at(state: &PreviewState, timing: &PreviewTiming) -> f64 {
    let since = state.since.unwrap_or(0.0);
    (since + timing.intent_ms).max(state.still_since.unwrap_or(since) + timing.intent_still_ms)
}

/// Montrée sur l'image du titre, la vidéo n'a pas encore sa première image.
fn awaiting_video(state: &PreviewState) -> bool {
    matches!(state.phase, PreviewPhase::Buffering | PreviewPhase::Shown)
        && !state.video_ready
        && state.ready_by.is_some()
}

fn on_still(state: &PreviewState) -> bool {
    state.phase == PreviewPhase::Buffering && state.still_ready && state.video_fragment
}

fn revealable(state: &PreviewState, at: f64, timing: &PreviewTiming) -> bool {
    (state.phase == PreviewPhase::Ready || on_still(state)) && at >= reveal_at(state, timing)
}

/// Un nouveau cycle : l'intention court depuis `at`.
fn begin(state: PreviewState, at: f64) -> PreviewState {
    PreviewState {
        phase: PreviewPhase::Intent,
        since: Some(at),
        still_since: Some(at),
        ready_by: None,
        video_ready: false,
        video_fragment: false,
        still_ready: false,
        exit_until: None,
        resumable: false,
        cycle: state.cycle + 1.0,
        failure: None,
        retry_at: None,
        retries: 0.0,
        attempt: 0.0,
        ..state
    }
}

/// Quitte l'aperçu en cours ; une lecture montrée garde sa vidéo le temps du fondu.
fn leave(
    state: PreviewState,
    at: f64,
    phase: PreviewPhase,
    resumable: bool,
    failure: Option<PreviewFailure>,
    timing: &PreviewTiming,
) -> PreviewState {
    let was_shown = state.phase == PreviewPhase::Shown;
    let failure = failure.or(if phase == PreviewPhase::Failed {
        state.failure
    } else {
        None
    });
    PreviewState {
        phase,
        ready_by: None,
        retry_at: None,
        exit_until: if was_shown {
            Some(at + timing.exit_ms)
        } else {
            state.exit_until
        },
        resumable: if was_shown {
            resumable
        } else {
            state.resumable && resumable
        },
        failure,
        ..state
    }
}

/// Fait passer toutes les échéances atteintes à `at`.
fn elapse(state: PreviewState, at: f64, timing: &PreviewTiming) -> PreviewState {
    let mut next = state;
    if next.exit_until.is_some_and(|until| at >= until) {
        next = PreviewState {
            exit_until: None,
            resumable: false,
            ..next
        };
    }
    if next.phase == PreviewPhase::Intent && next.since.is_some() && at >= intent_at(&next, timing) {
        next.phase = PreviewPhase::Fetching;
    }
    if next.phase == PreviewPhase::Fetching && next.retry_at.is_some_and(|retry| at >= retry) {
        next.retry_at = None;
        next.attempt += 1.0;
    }
    if awaiting_video(&next) && next.ready_by.is_some_and(|by| at >= by) {
        next = leave(
            next,
            at,
            PreviewPhase::Failed,
            false,
            Some(PreviewFailure::Video),
            timing,
        );
    }
    if revealable(&next, at, timing) {
        next.phase = PreviewPhase::Shown;
    }
    next
}

/// Le réducteur.
pub fn reduce(state: &PreviewState, event: &PreviewEvent, timing: &PreviewTiming) -> PreviewState {
    use PreviewEvent as E;
    use PreviewPhase as P;
    let at = event.at();
    let state0 = if matches!(event, E::Tick { .. }) {
        state.clone()
    } else {
        elapse(state.clone(), at, timing)
    };
    let failed = |s: PreviewState, why| leave(s, at, P::Failed, false, Some(why), timing);
    match *event {
        E::Tick { .. } => elapse(state.clone(), at, timing),
        E::Hover { .. } => {
            if state0.hovered {
                return state0;
            }
            let hovered = PreviewState {
                hovered: true,
                ..state0
            };
            if hovered.blocked {
                return hovered;
            }
            if hovered.exit_until.is_some() && hovered.resumable {
                let ready_by = if hovered.video_ready {
                    None
                } else {
                    Some(at + timing.ready_timeout_ms)
                };
                return PreviewState {
                    phase: P::Shown,
                    exit_until: None,
                    resumable: false,
                    ready_by,
                    ..hovered
                };
            }
            begin(hovered, at)
        }
        E::Unhover { .. } => {
            if !state0.hovered {
                return state0;
            }
            let unhovered = PreviewState {
                hovered: false,
                ..state0
            };
            if unhovered.phase.active() || matches!(unhovered.phase, P::Ended | P::Failed) {
                leave(unhovered, at, P::Idle, true, None, timing)
            } else {
                unhovered
            }
        }
        E::Move { .. } => {
            if state0.phase == P::Intent {
                let still = state0.still_since.unwrap_or(at).max(at);
                PreviewState {
                    still_since: Some(still),
                    ..state0
                }
            } else {
                state0
            }
        }
        E::Block { .. } => {
            if state0.blocked {
                return state0;
            }
            let blocked = PreviewState {
                blocked: true,
                ..state0
            };
            if blocked.phase.active() {
                leave(blocked, at, P::Idle, false, None, timing)
            } else {
                blocked
            }
        }
        E::Unblock { .. } => {
            if !state0.blocked {
                return state0;
            }
            let unblocked = PreviewState {
                blocked: false,
                ..state0
            };
            if unblocked.hovered && unblocked.phase == P::Idle {
                begin(unblocked, at)
            } else {
                unblocked
            }
        }
        E::StreamFound { .. } => {
            if state0.phase == P::Fetching {
                PreviewState {
                    phase: P::Buffering,
                    ready_by: Some(at + timing.ready_timeout_ms),
                    ..state0
                }
            } else {
                state0
            }
        }
        E::StreamMissing { .. } => {
            if state0.phase == P::Fetching {
                failed(state0, PreviewFailure::Missing)
            } else {
                state0
            }
        }
        E::StreamRetry { retry_at, .. } => {
            if state0.phase != P::Fetching || state0.retry_at.is_some() {
                return state0;
            }
            if state0.retries >= timing.max_retries {
                return failed(state0, PreviewFailure::Missing);
            }
            PreviewState {
                retry_at: Some(at.max(retry_at)),
                retries: state0.retries + 1.0,
                ..state0
            }
        }
        E::VideoReady { .. } => {
            if !state0.phase.video() && state0.exit_until.is_none() {
                return state0;
            }
            let buffering = state0.phase == P::Buffering;
            let reveal = reveal_at(&state0, timing);
            let ready = PreviewState {
                video_ready: true,
                ready_by: None,
                ..state0
            };
            if !buffering {
                return ready;
            }
            let phase = if at >= reveal { P::Shown } else { P::Ready };
            PreviewState { phase, ..ready }
        }
        E::StillReady { .. } => {
            if !state0.phase.video() || state0.still_ready {
                return state0;
            }
            let still = PreviewState {
                still_ready: true,
                ..state0
            };
            shown_if_revealable(still, at, timing)
        }
        E::VideoFragment { .. } => {
            if !state0.phase.video() || state0.video_fragment {
                return state0;
            }
            let flowing = PreviewState {
                video_fragment: true,
                ..state0
            };
            shown_if_revealable(flowing, at, timing)
        }
        E::VideoFailed { .. } => {
            if state0.phase.video() {
                failed(state0, PreviewFailure::Video)
            } else {
                state0
            }
        }
        E::VideoEnded { .. } => {
            if state0.phase == P::Shown {
                leave(state0, at, P::Ended, false, None, timing)
            } else if state0.phase.video() {
                failed(state0, PreviewFailure::Video)
            } else {
                state0
            }
        }
        E::Preempted { .. } => {
            if state0.phase.active() {
                leave(state0, at, P::Ended, false, None, timing)
            } else {
                state0
            }
        }
        E::Restart { .. } => {
            let dropped = PreviewState {
                phase: P::Idle,
                ready_by: None,
                retry_at: None,
                exit_until: None,
                resumable: false,
                failure: None,
                ..state0
            };
            if dropped.hovered && !dropped.blocked {
                begin(dropped, at)
            } else {
                dropped
            }
        }
    }
}

fn shown_if_revealable(state: PreviewState, at: f64, timing: &PreviewTiming) -> PreviewState {
    if revealable(&state, at, timing) {
        PreviewState {
            phase: PreviewPhase::Shown,
            ..state
        }
    } else {
        state
    }
}

/// La prochaine échéance (ms) à surveiller, `None` s'il n'y a rien à attendre.
pub fn next_deadline(state: &PreviewState, timing: &PreviewTiming) -> Option<f64> {
    let mut deadlines = Vec::new();
    deadlines.extend(state.exit_until);
    if state.phase == PreviewPhase::Intent && state.since.is_some() {
        deadlines.push(intent_at(state, timing));
    }
    if state.phase == PreviewPhase::Fetching {
        deadlines.extend(state.retry_at);
    }
    if awaiting_video(state) {
        deadlines.extend(state.ready_by);
    }
    if state.phase == PreviewPhase::Ready || on_still(state) {
        deadlines.push(reveal_at(state, timing));
    }
    deadlines.into_iter().reduce(f64::min)
}
