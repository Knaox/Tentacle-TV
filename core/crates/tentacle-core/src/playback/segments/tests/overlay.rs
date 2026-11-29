//! L'arbitre d'overlay, l'entrée de cadre de la coquille, la normalisation historique.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::support::segment;
use crate::parity;
use crate::playback::segments::*;

const RUNTIME: f64 = 1_440_000.0;

fn arbiter(segments: Vec<ResolvedSegment>, position_ms: f64) -> OverlayArbiterInput {
    OverlayArbiterInput {
        eligibility: AutoNextEligibilityInput {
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
        },
        playback_ended: false,
        controls_visible: None,
        muted_segments: None,
        dismissed: OverlayDismissals::default(),
        countdowns: OverlayCountdowns {
            skip: Some(4.0),
            next: Some(9.0),
        },
    }
}

fn outro_with_scene() -> Vec<ResolvedSegment> {
    let mut outro = segment(SegmentType::Outro, 1_300_000.0, 1_380_000.0);
    outro.has_content_after = true;
    vec![outro]
}

#[test]
fn credits_running_to_the_end_show_the_card_and_no_button() {
    let to_the_end = vec![segment(SegmentType::Outro, 1_300_000.0, RUNTIME)];
    let mut input = arbiter(to_the_end, 1_310_000.0);
    let card = PlayerOverlay::NextCard {
        countdown_seconds: Some(9.0),
        is_final: false,
    };
    assert_eq!(arbitrate_overlay(&input), card);
    // Watch Together : rien ne s'enchaîne avant « tous prêts ».
    input.eligibility.frame.group_hold = Some(true);
    assert_ne!(arbitrate_overlay(&input), card);
    // Fin de lecture : l'affiche, son refus à elle.
    input.playback_ended = true;
    input.dismissed.next_card = true;
    let poster = PlayerOverlay::NextCard {
        countdown_seconds: Some(9.0),
        is_final: true,
    };
    assert_eq!(arbitrate_overlay(&input), poster);
    input.dismissed.final_card = true;
    assert_eq!(arbitrate_overlay(&input), PlayerOverlay::None);
}

#[test]
fn the_skip_button_beats_the_card_and_a_refused_passage_hushes_the_pill() {
    let mut input = arbiter(outro_with_scene(), 1_310_000.0);
    let PlayerOverlay::Skip {
        label_key,
        action,
        countdown_seconds,
        auto,
        dismissible,
        ..
    } = arbitrate_overlay(&input)
    else {
        panic!("un bouton de saut");
    };
    assert_eq!(label_key, SkipLabelKey::SkipToPostCredits);
    assert_eq!(action, SkipAction::Seek { to_ms: 1_380_000.0 });
    // Le générique d'un épisode est en « bouton » par défaut : aucun décompte.
    assert_eq!((countdown_seconds, auto, dismissible), (None, false, true));

    // Refusé : la pilule rend la main… sauf passage en sourdine, sur l'image nue.
    input.dismissed.segments = BTreeMap::from([(SegmentType::Outro, true)]);
    assert_eq!(
        arbitrate_overlay(&input),
        PlayerOverlay::NextButton { dismissible: true }
    );
    input.muted_segments = Some(vec![SegmentType::Outro]);
    assert_eq!(arbitrate_overlay(&input), PlayerOverlay::None);
    input.controls_visible = Some(true);
    assert_eq!(
        arbitrate_overlay(&input),
        PlayerOverlay::NextButton { dismissible: true }
    );
}

#[test]
fn the_frame_input_holds_skips_only_in_a_room_that_is_not_ready() {
    let mut player = OverlayFrameInput {
        segments: Vec::new(),
        position_seconds: 1.2345,
        has_started: true,
        is_episode: true,
        has_next_episode: false,
        group_session: Some(true),
        group_skip_held: Some(true),
    };
    let settings = default_playback_settings();
    let frame = build_frame_input(&player, &settings);
    assert_eq!((frame.position_ms, frame.group_hold), (1_235.0, Some(true)));
    player.group_session = None;
    assert_eq!(build_frame_input(&player, &settings).group_hold, Some(false));
}

#[test]
fn the_wire_names_of_the_overlay_are_those_of_the_typescript() {
    let card = PlayerOverlay::NextCard {
        countdown_seconds: None,
        is_final: true,
    };
    assert_eq!(
        serde_json::to_string(&card).ok().as_deref(),
        Some(r#"{"kind":"nextCard","countdownSeconds":null,"final":true}"#)
    );
    assert_eq!(
        serde_json::to_string(&PlayerOverlay::None).ok().as_deref(),
        Some(r#"{"kind":"none"}"#)
    );
}

#[test]
fn the_arbiter_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<OverlayArbiterInput, PlayerOverlay>("playback/segments.overlayArbiter.cases.json");
    assert!(cases.len() >= 180, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(arbitrate_overlay(&case.input), case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct FrameInput {
    player: OverlayFrameInput,
    settings: PlaybackSettings,
}

#[test]
fn the_frame_input_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<FrameInput, SkipCandidateInput>("playback/segments.overlayFrame.cases.json");
    assert!(cases.len() >= 50, "le jeu de cas communs est trop mince");
    for case in cases {
        let frame = build_frame_input(&case.input.player, &case.input.settings);
        assert_eq!(frame, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct NormalizeInput {
    raw: RawSkipSources,
    #[serde(default)]
    chapters: Option<Vec<ChapterMarker>>,
}

#[test]
fn the_legacy_normalisation_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<NormalizeInput, SkipSegments>("playback/segments.skipSegments.cases.json");
    assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
    for case in cases {
        let found = normalize_skip_segments(&case.input.raw, case.input.chapters.as_deref());
        assert_eq!(found, case.expected, "{}", case.name);
    }
}

#[test]
fn a_chapter_without_a_name_names_nothing() {
    // Le TypeScript lèverait (`null.toLowerCase()`) : ici, le chapitre est ignoré.
    let chapters = [
        ChapterMarker {
            start_position_ticks: 0.0,
            name: None,
        },
        ChapterMarker {
            start_position_ticks: 13_000_000_000.0,
            name: Some("Credits".to_owned()),
        },
    ];
    let found = normalize_skip_segments(&RawSkipSources::default(), Some(&chapters));
    assert_eq!(found.intro, None);
    assert_eq!(
        found.credits,
        Some(SegmentTimestamps {
            start: 1_300.0,
            end: 1_420.0
        })
    );
}
