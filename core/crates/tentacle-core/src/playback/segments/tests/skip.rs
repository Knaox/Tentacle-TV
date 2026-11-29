//! Les sourdines, les réglages « avant la fin » et le candidat de saut.

use serde::Deserialize;

use super::support::{FlatNumber, same_number, segment};
use crate::parity;
use crate::playback::segments::*;

fn frame(
    segments: Vec<ResolvedSegment>,
    position_ms: f64,
    is_episode: bool,
    has_next_episode: bool,
) -> SkipCandidateInput {
    SkipCandidateInput {
        segments,
        position_ms,
        has_started: true,
        is_episode,
        has_next_episode,
        settings: default_playback_settings(),
        group_hold: None,
    }
}

#[test]
fn the_cross_hides_the_button_until_the_controls_come_back() {
    let muted = [SegmentType::Intro];
    assert!(is_segment_silenced(muted.as_slice(), SegmentType::Intro, None));
    assert!(is_segment_silenced(muted.as_slice(), SegmentType::Intro, Some(false)));
    assert!(!is_segment_silenced(muted.as_slice(), SegmentType::Intro, Some(true)));
    assert!(!is_segment_silenced(muted.as_slice(), SegmentType::Outro, None));
    // Revenir derrière le refus le lève — sauf en séance, où la position n'est pas la nôtre.
    let refused_at = [(SegmentType::Intro, 30_000.0), (SegmentType::Outro, 1_310_000.0)];
    assert_eq!(
        segments_to_release(&refused_at, 28_000.0, false),
        [SegmentType::Intro, SegmentType::Outro]
    );
    assert_eq!(segments_to_release(&refused_at, 29_500.0, false), [SegmentType::Outro]);
    assert!(segments_to_release(&refused_at, 28_000.0, true).is_empty());
    assert!(!has_rewound_past_skip(0.0, None));
}

#[test]
fn nothing_is_skipped_before_everyone_is_ready() {
    let segments = vec![segment(SegmentType::Intro, 0.0, 90_000.0)];
    let mut input = frame(segments, 5_000.0, true, true);
    let candidate = find_skip_candidate(&input).expect("un bouton");
    assert_eq!(candidate.label_key, SkipLabelKey::SkipIntro);
    assert_eq!(candidate.action, SkipAction::Seek { to_ms: 90_000.0 });
    input.group_hold = Some(true);
    assert_eq!(find_skip_candidate(&input), None);
}

#[test]
fn the_credits_button_only_shows_when_skipping_means_something_else_than_next_episode() {
    let to_the_end = vec![segment(SegmentType::Outro, 1_300_000.0, 1_440_000.0)];
    // Épisode + suivant + générique jusqu'au bout : la carte parle.
    assert_eq!(
        find_skip_candidate(&frame(to_the_end.clone(), 1_310_000.0, true, true)),
        None
    );
    // Film sans scène derrière : plus rien du tout.
    assert_eq!(
        find_skip_candidate(&frame(to_the_end.clone(), 1_310_000.0, false, false)),
        None
    );
    // Dernier épisode, générique PRINCIPAL : « terminer », en bouton imposé.
    let mut last = frame(to_the_end, 1_310_000.0, true, false);
    last.settings.outro.action = SegmentAction::Auto;
    let candidate = find_skip_candidate(&last).expect("un bouton");
    assert_eq!(candidate.label_key, SkipLabelKey::EndPlayback);
    assert_eq!(candidate.action, SkipAction::EndOfPlayback);
    assert_eq!(candidate.settings.action, SegmentAction::Button);
    // Générique FINAL (un autre s'est terminé avant lui) : le réglage tient.
    let mut main = segment(SegmentType::Outro, 1_200_000.0, 1_290_000.0);
    main.has_content_after = true;
    last.segments = vec![main, segment(SegmentType::Outro, 1_320_000.0, 1_440_000.0)];
    last.position_ms = 1_330_000.0;
    let candidate = find_skip_candidate(&last).expect("un bouton");
    assert_eq!(candidate.settings.action, SegmentAction::Auto);
    last.position_ms = 1_210_000.0;
    let candidate = find_skip_candidate(&last).expect("un bouton");
    assert_eq!(candidate.label_key, SkipLabelKey::SkipToPostCredits);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MutingInput {
    muted: Vec<SegmentType>,
    kind: SegmentType,
    #[serde(default)]
    controls_visible: Option<bool>,
    position_ms: FlatNumber,
    target_ms: Option<FlatNumber>,
    refused_at: Vec<(SegmentType, f64)>,
    group_session: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MutingExpected {
    silenced: bool,
    silenced_by_map: bool,
    rewound: bool,
    rewound_into: Vec<SegmentType>,
    to_release: Vec<SegmentType>,
}

#[test]
fn the_muting_rules_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<MutingInput, MutingExpected>("playback/segments.skipMuting.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        let position_ms = input.position_ms.value();
        let target_ms = input.target_ms.as_ref().map(FlatNumber::value);
        let (muted, refused_at) = (input.muted.as_slice(), input.refused_at.as_slice());
        let silenced = is_segment_silenced(muted, input.kind, input.controls_visible);
        assert_eq!(silenced, expected.silenced, "sourdine — {name}");
        let by_map = is_segment_silenced(refused_at, input.kind, input.controls_visible);
        assert_eq!(by_map, expected.silenced_by_map, "sourdine par table — {name}");
        assert_eq!(
            has_rewound_past_skip(position_ms, target_ms),
            expected.rewound,
            "retour — {name}"
        );
        assert_eq!(
            segments_rewound_into(refused_at, position_ms),
            expected.rewound_into,
            "levées — {name}"
        );
        let released = segments_to_release(refused_at, position_ms, input.group_session);
        assert_eq!(released, expected.to_release, "à lever — {name}");
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BeforeEndInput {
    next: NextEpisodeSettings,
    library_id: Option<String>,
    runtime_ms: FlatNumber,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BeforeEndExpected {
    target: Option<BeforeEndTarget>,
    position_ms: Option<FlatNumber>,
}

#[test]
fn the_before_end_threshold_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<BeforeEndInput, BeforeEndExpected>("playback/segments.beforeEnd.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, name) = (&case.input, &case.name);
        let target = resolve_before_end(&input.next, input.library_id.as_deref());
        assert_eq!(target, case.expected.target, "seuil — {name}");
        let position = target.and_then(|target| before_end_position_ms(&target, input.runtime_ms.value()));
        let expected = case.expected.position_ms.as_ref().map(FlatNumber::value);
        let same = match (position, expected) {
            (Some(position), Some(expected)) => same_number(position, expected),
            (None, None) => true,
            _ => false,
        };
        assert!(same, "position {position:?} au lieu de {expected:?} — {name}");
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DefaultsExpected {
    settings: PlaybackSettings,
    before_end_default: BeforeEndTarget,
}

#[test]
fn the_shipped_settings_are_those_of_the_typescript() {
    let cases = parity::load::<serde_json::Value, DefaultsExpected>("playback/segments.defaultSettings.cases.json");
    assert_eq!(cases.len(), 1);
    assert_eq!(default_playback_settings(), cases[0].expected.settings);
    assert_eq!(BEFORE_END_DEFAULT, cases[0].expected.before_end_default);
}

#[derive(Deserialize)]
struct CandidateInput {
    #[serde(flatten)]
    frame: SkipCandidateInput,
    kind: SegmentType,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CandidateExpected {
    candidate: Option<SkipCandidate>,
    settings_for: Option<SegmentSettings>,
}

#[test]
fn the_skip_candidate_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<CandidateInput, CandidateExpected>("playback/segments.skipCandidate.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let (frame, name) = (&case.input.frame, &case.name);
        assert_eq!(find_skip_candidate(frame), case.expected.candidate, "candidat — {name}");
        let settings = segment_settings_for(&frame.settings, case.input.kind, frame.is_episode).copied();
        assert_eq!(settings, case.expected.settings_for, "réglage — {name}");
    }
}
