//! L'épisode suivant : quand il se propose, et le moteur qui l'enchaîne.

use serde::Deserialize;

use super::support::{FlatNumber, same_number, segment};
use crate::parity;
use crate::playback::segments::*;

const RUNTIME: f64 = 1_440_000.0;

fn eligibility(segments: Vec<ResolvedSegment>, position_ms: f64) -> AutoNextEligibilityInput {
    AutoNextEligibilityInput {
        frame: SkipCandidateInput {
            segments,
            position_ms,
            has_started: true,
            is_episode: true,
            has_next_episode: true,
            settings: default_playback_settings(),
            group_hold: None,
        },
        runtime_ms: RUNTIME,
        library_id: None,
        post_credits_claimed: None,
    }
}

#[test]
fn the_card_never_covers_a_post_credits_scene_but_the_next_episode_stays_reachable() {
    let mut main = segment(SegmentType::Outro, 1_300_000.0, 1_380_000.0);
    main.has_content_after = true;
    let segments = [main];
    let next = default_playback_settings().next;
    let card = |position| next_card_trigger_reached(position, RUNTIME, &segments, &next, None);
    let reachable = |position| next_episode_reachable(position, RUNTIME, &segments, &next, None);
    assert!(card(1_300_000.0) && card(1_378_999.0));
    // La fenêtre se ferme au même endroit que celle du bouton de saut.
    assert!(!card(1_379_000.0) && !card(1_400_000.0));
    assert!(reachable(1_400_000.0) && !reachable(1_299_999.0));
    // Sans générique : le repli de la bibliothèque (98 %).
    assert!(next_card_trigger_reached(1_411_200.0, RUNTIME, &[], &next, None));
    assert!(!next_card_trigger_reached(1_411_199.0, RUNTIME, &[], &next, None));
    assert!(!next_card_trigger_reached(1_411_200.0, 0.0, &[], &next, None));
}

#[test]
fn a_button_a_claim_or_a_held_room_silence_the_card_and_its_timer() {
    let to_the_end = vec![segment(SegmentType::Outro, 1_300_000.0, RUNTIME)];
    let mut input = eligibility(to_the_end, 1_310_000.0);
    assert!(auto_next_eligible(&input));
    input.post_credits_claimed = Some(true);
    assert!(!auto_next_eligible(&input));
    input.post_credits_claimed = None;
    input.frame.group_hold = Some(true);
    assert!(!auto_next_eligible(&input));
    input.frame.group_hold = None;
    // Dernier épisode : « terminer » occupe la surface.
    input.frame.has_next_episode = false;
    assert!(!auto_next_eligible(&input));
}

#[test]
fn the_countdown_expires_before_the_end_of_the_media_and_chains_once() {
    assert_eq!(armed_countdown_ms(10_000.0, 4_000.0), 3_500.0);
    assert_eq!(armed_countdown_ms(10_000.0, 0.0), 10_000.0);
    assert_eq!(armed_countdown_ms(10_000.0, 400.0), 0.0);
    let config = AutoNextConfig {
        has_next_episode: true,
        next_countdown: true,
        next_auto_play: true,
        next_countdown_ms: None,
    };
    let tick = |elapsed_ms| AutoNextInput::Frame {
        eligible: true,
        ended: false,
        elapsed_ms,
        remaining_media_ms: Some(4_000.0),
    };
    let (armed, effect) = decide_auto_next(&auto_next_idle(), &tick(0.0), &config);
    assert_eq!(
        (armed.phase, armed.remaining_ms, armed.armed_ms),
        (AutoNextPhase::Card, Some(3_500.0), Some(3_500.0))
    );
    assert_eq!(effect, AutoNextEffect::None);
    assert_eq!(displayed_next_countdown(&armed), Some(4.0));
    let (expired, effect) = decide_auto_next(&armed, &tick(3_500.0), &config);
    assert_eq!(effect, AutoNextEffect::NextEpisode);
    assert!(expired.chained && expired.remaining_ms.is_none());
    // Une seule fois : enchaîné, plus rien ne part.
    let (_, effect) = decide_auto_next(&expired, &tick(1_000.0), &config);
    assert_eq!(effect, AutoNextEffect::None);
    let (_, effect) = decide_auto_next(&expired, &AutoNextInput::PlayNow, &config);
    assert_eq!(effect, AutoNextEffect::None);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TriggersExpected {
    trigger_reached: bool,
    reachable: bool,
    eligible: bool,
}

#[test]
fn the_next_triggers_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<AutoNextEligibilityInput, TriggersExpected>("playback/segments.nextTriggers.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        let (frame, library) = (&input.frame, input.library_id.as_deref());
        let (position, next) = (frame.position_ms, &frame.settings.next);
        let reached = next_card_trigger_reached(position, input.runtime_ms, &frame.segments, next, library);
        assert_eq!(reached, expected.trigger_reached, "fiche — {name}");
        let reachable = next_episode_reachable(position, input.runtime_ms, &frame.segments, next, library);
        assert_eq!(reachable, expected.reachable, "accès — {name}");
        assert_eq!(auto_next_eligible(input), expected.eligible, "éligibilité — {name}");
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EngineInput {
    state: AutoNextState,
    input: AutoNextInput,
    config: AutoNextConfig,
    #[serde(default)]
    elapsed_override: Option<FlatNumber>,
    #[serde(default)]
    remaining_media_override: Option<FlatNumber>,
}

impl EngineInput {
    /// L'évènement, avec les nombres que JSON ne porte pas remis en place.
    fn event(&self) -> AutoNextInput {
        match &self.input {
            AutoNextInput::Frame {
                eligible,
                ended,
                elapsed_ms,
                remaining_media_ms,
            } => AutoNextInput::Frame {
                eligible: *eligible,
                ended: *ended,
                elapsed_ms: self.elapsed_override.as_ref().map_or(*elapsed_ms, FlatNumber::value),
                remaining_media_ms: self
                    .remaining_media_override
                    .as_ref()
                    .map(FlatNumber::value)
                    .or(*remaining_media_ms),
            },
            other => other.clone(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EngineExpected {
    state: AutoNextState,
    effect: AutoNextEffect,
    displayed: Option<f64>,
    displayed_before: Option<f64>,
}

#[test]
fn the_auto_next_engine_matches_the_typescript_reducer_on_the_shared_cases() {
    let cases = parity::load::<EngineInput, EngineExpected>("playback/segments.autoNext.cases.json");
    assert!(cases.len() >= 300, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        let (state, effect) = decide_auto_next(&input.state, &input.event(), &input.config);
        assert_eq!(state, expected.state, "état — {name}");
        assert_eq!(effect, expected.effect, "effet — {name}");
        assert_eq!(
            displayed_next_countdown(&state),
            expected.displayed,
            "secondes — {name}"
        );
        assert_eq!(
            displayed_next_countdown(&input.state),
            expected.displayed_before,
            "secondes avant — {name}"
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArmedInput {
    configured_ms: FlatNumber,
    remaining_media_ms: FlatNumber,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArmedExpected {
    armed_ms: FlatNumber,
}

#[test]
fn the_armed_countdown_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ArmedInput, ArmedExpected>("playback/segments.armedCountdown.cases.json");
    assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
    for case in cases {
        let armed = armed_countdown_ms(case.input.configured_ms.value(), case.input.remaining_media_ms.value());
        let expected = case.expected.armed_ms.value();
        assert!(
            same_number(armed, expected),
            "{armed} au lieu de {expected} — {}",
            case.name
        );
    }
}
