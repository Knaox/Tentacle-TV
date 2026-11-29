//! La machine aux temps du SALON (repris de tv-core `trailerPreviewTv.test.ts`,
//! la règle est ici) : un parcours de rangée ne demande rien, la demande au
//! focus tenu, la révélation au délai et sur la première image.

use serde_json::Value;

use super::door::step_of;
use super::machine::reduce;
use super::state::{INITIAL_PREVIEW_STATE, PreviewEvent as E, PreviewFailure, PreviewPhase, PreviewState};
use super::timing::{PreviewProfile, PreviewTiming, TV_TRAILER_PREVIEW_TIMING, profile_timing};

fn tv() -> PreviewTiming {
    profile_timing(PreviewProfile::Tv, &Value::Null)
}

fn run(events: &[E], state: PreviewState) -> PreviewState {
    let timing = tv();
    events
        .iter()
        .fold(state, |current, event| reduce(&current, event, &timing))
}

fn visible(state: &PreviewState) -> bool {
    step_of(state.clone(), &tv()).visible
}

#[test]
fn the_living_room_timing_follows_the_chosen_delay() {
    assert_eq!(
        tv(),
        TV_TRAILER_PREVIEW_TIMING,
        "le défaut est celui des temps du salon"
    );
    let at = |delay: f64| profile_timing(PreviewProfile::Tv, &Value::from(delay));
    assert_eq!((at(800.0).intent_ms, at(800.0).reveal_ms), (450.0, 800.0));
    assert_eq!(
        (at(500.0).intent_ms, at(500.0).reveal_ms),
        (450.0, 800.0),
        "0,5 s n'est pas offert"
    );
    assert_eq!((at(1200.0).intent_ms, at(1200.0).reveal_ms), (850.0, 1200.0));
    assert_eq!((at(2000.0).intent_ms, at(2000.0).reveal_ms), (1650.0, 2000.0));
    assert_eq!((tv().intent_still_ms, tv().volume), (0.0, 0.7));
}

#[test]
fn walking_a_row_asks_for_nothing_and_a_held_focus_does() {
    let mut state = INITIAL_PREVIEW_STATE;
    for step in 0..10 {
        let at = f64::from(step) * 400.0;
        state = run(
            &[
                E::Hover { at },
                E::Tick { at: at + 399.0 },
                E::Unhover { at: at + 399.0 },
            ],
            state,
        );
        assert!(!step_of(state.clone(), &tv()).wants_stream);
    }
    let held = run(&[E::Hover { at: 0.0 }, E::Tick { at: 449.0 }], INITIAL_PREVIEW_STATE);
    assert_eq!(held.phase, PreviewPhase::Intent);
    assert_eq!(run(&[E::Tick { at: 450.0 }], held).phase, PreviewPhase::Fetching);
}

#[test]
fn the_video_shows_at_the_delay_and_only_with_its_first_frame() {
    let ready = run(
        &[
            E::Hover { at: 0.0 },
            E::Tick { at: 450.0 },
            E::StreamFound { at: 500.0 },
            E::VideoReady { at: 700.0 },
        ],
        INITIAL_PREVIEW_STATE,
    );
    assert!(!visible(&ready));
    assert!(!visible(&run(&[E::Tick { at: 799.0 }], ready.clone())));
    assert!(visible(&run(&[E::Tick { at: 800.0 }], ready)));
    let late = run(
        &[
            E::Hover { at: 0.0 },
            E::Tick { at: 450.0 },
            E::StreamFound { at: 500.0 },
            E::Tick { at: 900.0 },
        ],
        INITIAL_PREVIEW_STATE,
    );
    assert!(!visible(&late));
    assert!(visible(&run(&[E::VideoReady { at: 1_300.0 }], late)));
}

#[test]
fn a_stalled_stream_fails_at_eight_seconds_and_a_leaving_focus_fades_out() {
    let stalled = run(
        &[
            E::Hover { at: 0.0 },
            E::Tick { at: 1_000.0 },
            E::StreamFound { at: 1_100.0 },
            E::Tick { at: 5_000.0 },
        ],
        INITIAL_PREVIEW_STATE,
    );
    assert!(!visible(&stalled));
    let failed = run(&[E::Tick { at: 9_100.0 }], stalled);
    assert_eq!(
        (failed.phase, failed.failure),
        (PreviewPhase::Failed, Some(PreviewFailure::Video))
    );
    let shown = run(
        &[
            E::Hover { at: 0.0 },
            E::Tick { at: 1_000.0 },
            E::StreamFound { at: 1_100.0 },
            E::VideoReady { at: 1_200.0 },
            E::Tick { at: 1_800.0 },
        ],
        INITIAL_PREVIEW_STATE,
    );
    let leaving = run(&[E::Unhover { at: 3_000.0 }], shown);
    assert!(!visible(&leaving));
    assert_eq!(leaving.exit_until, Some(3_220.0));
    assert_eq!(run(&[E::Tick { at: 3_300.0 }], leaving).exit_until, None);
}
