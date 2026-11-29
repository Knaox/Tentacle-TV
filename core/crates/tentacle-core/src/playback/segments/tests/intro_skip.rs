//! Le réducteur du saut d'intro : décompte, refus, saut en vol.

use serde::Deserialize;

use super::support::{FlatNumber, same_number};
use crate::parity;
use crate::playback::segments::*;

fn tick(elapsed_ms: f64) -> IntroSkipInput {
    IntroSkipInput::Frame {
        visible: true,
        active: true,
        elapsed_ms,
        delay_ms: None,
    }
}

#[test]
fn the_countdown_runs_then_skips_and_the_pill_hides_while_the_skip_lands() {
    let (state, action) = decide_intro_skip(INTRO_SKIP_IDLE, tick(1_000.0), false);
    assert_eq!(state, IntroSkipState::Countdown { remaining_ms: 3_000.0 });
    assert_eq!(action, IntroSkipAction::None);
    assert_eq!(displayed_countdown(state), Some(3.0));
    let (state, _) = decide_intro_skip(state, tick(1_000.0), true);
    let (state, _) = decide_intro_skip(state, tick(1_000.0), true);
    assert_eq!(state, IntroSkipState::Countdown { remaining_ms: 1_000.0 });
    let (state, action) = decide_intro_skip(state, tick(1_000.0), true);
    assert_eq!(
        (state, action),
        (IntroSkipState::Skipped { since_ms: 0.0 }, IntroSkipAction::Skip)
    );
    assert!(!show_skip_pill(state, true));
    // Le saut n'a jamais abouti : après dix secondes, le bouton manuel revient.
    let (state, _) = decide_intro_skip(state, tick(10_000.0), true);
    assert_eq!(state, INTRO_SKIP_IDLE);
}

#[test]
fn a_refusal_holds_for_the_passage_and_falls_when_the_window_reopens() {
    let (state, _) = decide_intro_skip(
        IntroSkipState::Countdown { remaining_ms: 2_000.0 },
        IntroSkipInput::Dismiss,
        true,
    );
    assert_eq!(state, IntroSkipState::Dismissed);
    let (state, _) = decide_intro_skip(state, tick(1_000.0), true);
    assert_eq!(state, IntroSkipState::Dismissed);
    assert_eq!(displayed_countdown(state), None);
    // Front montant de la fenêtre : le refus d'un passage précédent ne la suit pas.
    let (state, _) = decide_intro_skip(state, tick(1_000.0), false);
    assert_eq!(state, IntroSkipState::Countdown { remaining_ms: 3_000.0 });
    // En séance Watch Together, le décompte local ne court jamais.
    assert!(countdown_allowed(None) && countdown_allowed(Some(false)) && !countdown_allowed(Some(true)));
}

/// L'état rendu par le TypeScript, ses nombres mis à plat (NaN, infinis).
#[derive(Deserialize)]
#[serde(tag = "name", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum FlatState {
    Idle,
    Countdown { remaining_ms: FlatNumber },
    Dismissed,
    Skipped { since_ms: FlatNumber },
}

fn same_state(state: IntroSkipState, expected: &FlatState) -> bool {
    match (state, expected) {
        (IntroSkipState::Idle, FlatState::Idle) | (IntroSkipState::Dismissed, FlatState::Dismissed) => true,
        (IntroSkipState::Countdown { remaining_ms }, FlatState::Countdown { remaining_ms: expected }) => {
            same_number(remaining_ms, expected.value())
        }
        (IntroSkipState::Skipped { since_ms }, FlatState::Skipped { since_ms: expected }) => {
            same_number(since_ms, expected.value())
        }
        _ => false,
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkipInput {
    state: IntroSkipState,
    input: IntroSkipInput,
    previous_visible: bool,
    #[serde(default)]
    elapsed_override: Option<FlatNumber>,
    #[serde(default)]
    group_session: Option<bool>,
}

impl SkipInput {
    /// L'évènement, avec l'écoulé que JSON ne porte pas remis en place.
    fn event(&self) -> IntroSkipInput {
        match (self.input, &self.elapsed_override) {
            (
                IntroSkipInput::Frame {
                    visible,
                    active,
                    delay_ms,
                    ..
                },
                Some(elapsed),
            ) => IntroSkipInput::Frame {
                visible,
                active,
                elapsed_ms: elapsed.value(),
                delay_ms,
            },
            (input, _) => input,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkipExpected {
    state: FlatState,
    action: IntroSkipAction,
    pill: bool,
    pill_before: bool,
    displayed: Option<FlatNumber>,
    displayed_before: Option<f64>,
    allowed: bool,
}

#[test]
fn the_intro_skip_reducer_matches_the_typescript_reducer_on_the_shared_cases() {
    let cases = parity::load::<SkipInput, SkipExpected>("playback/segments.introSkip.cases.json");
    assert!(cases.len() >= 300, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        let event = input.event();
        let (state, action) = decide_intro_skip(input.state, event, input.previous_visible);
        assert!(same_state(state, &expected.state), "état {state:?} — {name}");
        assert_eq!(action, expected.action, "geste — {name}");
        let visible = match event {
            IntroSkipInput::Frame { visible, .. } => visible,
            _ => true,
        };
        assert_eq!(show_skip_pill(state, visible), expected.pill, "pilule — {name}");
        let before = show_skip_pill(input.state, input.previous_visible);
        assert_eq!(before, expected.pill_before, "pilule avant — {name}");
        let displayed = displayed_countdown(state);
        let same = match (displayed, &expected.displayed) {
            (Some(displayed), Some(expected)) => same_number(displayed, expected.value()),
            (None, None) => true,
            _ => false,
        };
        assert!(same, "secondes {displayed:?} — {name}");
        assert_eq!(
            displayed_countdown(input.state),
            expected.displayed_before,
            "secondes avant — {name}"
        );
        assert_eq!(
            countdown_allowed(input.group_session),
            expected.allowed,
            "décompte local — {name}"
        );
    }
}
