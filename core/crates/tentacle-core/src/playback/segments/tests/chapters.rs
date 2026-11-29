//! Les chapitres : motifs des noms, comblement, affinage — et la garde de vraisemblance.

use serde::Deserialize;

use super::support::{Entries, bound, entries_of};
use crate::parity;
use crate::playback::segments::*;

fn chapter(name: &str, start_ms: f64) -> ChapterMarker {
    ChapterMarker {
        start_position_ticks: start_ms * TICKS_PER_MS,
        name: Some(name.to_owned()),
    }
}

/// Ce que les deux motifs disent d'un nom, vu par la règle qui les emploie tous les deux.
fn classify(name: &str) -> &'static str {
    let mut bounds = SegmentBoundsByType::default();
    let chapters = [chapter(name, 0.0), chapter("x", 60_000.0)];
    fill_from_chapters(&mut bounds, Some(&chapters), 600_000.0);
    if bounds.has(SegmentType::Intro) {
        "intro"
    } else if bounds.has(SegmentType::Outro) {
        "outro"
    } else {
        "rien"
    }
}

#[test]
fn the_last_named_credits_chapter_wins_and_ends_with_the_media() {
    let chapters = [
        chapter("Credits", 0.0),
        chapter("Scène", 500_000.0),
        chapter("Credits", 1_000_000.0),
    ];
    let mut bounds = SegmentBoundsByType::default();
    fill_from_chapters(&mut bounds, Some(&chapters), 1_440_000.0);
    assert_eq!(
        bounds.get(SegmentType::Outro),
        Some([bound(1_000_000.0, 1_440_000.0, SegmentSource::Chapters)].as_slice())
    );
    // Sans durée connue, aucun Outro de chapitre.
    let mut unknown = SegmentBoundsByType::default();
    fill_from_chapters(&mut unknown, Some(&chapters), 0.0);
    assert!(unknown.is_empty());
}

#[test]
fn machine_made_chapters_say_nothing() {
    let regular: Vec<ChapterMarker> = (0..12)
        .map(|index| chapter("Chapter", f64::from(index) * 600_000.0))
        .collect();
    assert_eq!(meaningful_chapter_starts(Some(&regular)), None);
    let disc = [
        chapter("a", 0.0),
        chapter("b", 433_000.0),
        chapter("c", 1_000_000.0),
        chapter("d", 1_395_000.0),
    ];
    assert_eq!(
        meaningful_chapter_starts(Some(&disc)),
        Some(vec![0.0, 433_000.0, 1_000_000.0, 1_395_000.0])
    );
    // Le chapitre dans le générique EST la scène post-générique.
    let mut bounds = SegmentBoundsByType::from_entries([(
        SegmentType::Outro,
        vec![bound(1_300_000.0, 1_440_000.0, SegmentSource::Jellyfin)],
    )]);
    refine_outro_with_chapters(&mut bounds, Some(&disc), 1_440_000.0);
    assert_eq!(
        bounds.get(SegmentType::Outro).map(|outros| outros[0].end_ms),
        Some(1_395_000.0)
    );
}

#[test]
fn an_intro_past_the_half_of_the_media_is_dropped_and_its_neighbour_survives() {
    // Re:Zero S4E4 : Intro 19:12 → 20:00 sur 23:30.
    let mut bounds = SegmentBoundsByType::from_entries([
        (
            SegmentType::Intro,
            vec![bound(1_152_000.0, 1_200_000.0, SegmentSource::Jellyfin)],
        ),
        (
            SegmentType::Outro,
            vec![bound(1_152_000.0, 1_236_000.0, SegmentSource::Jellyfin)],
        ),
    ]);
    apply_claim_guards(&mut bounds, 1_410_000.0);
    assert!(!bounds.has(SegmentType::Intro));
    assert!(bounds.has(SegmentType::Outro));
}

#[derive(Deserialize)]
struct NameInput {
    name: String,
}

#[derive(Deserialize)]
struct NameExpected {
    credits: bool,
    motif: String,
}

#[test]
fn the_chapter_names_match_the_typescript_patterns_on_the_shared_cases() {
    let cases = parity::load::<NameInput, NameExpected>("playback/segments.chapterNames.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.input.name;
        assert_eq!(
            is_credits_chapter_name(name),
            case.expected.credits,
            "générique — {name:?}"
        );
        assert_eq!(classify(name), case.expected.motif, "motif — {name:?}");
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChapterInput {
    bounds: Entries,
    chapters: Option<Vec<ChapterMarker>>,
    runtime_ms: f64,
}

#[derive(Deserialize)]
struct ChapterExpected {
    filled: Entries,
    starts: Option<Vec<f64>>,
    refined: Entries,
}

#[test]
fn the_chapter_rules_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<ChapterInput, ChapterExpected>("playback/segments.chapters.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let ChapterInput {
            bounds,
            chapters,
            runtime_ms,
        } = &case.input;
        let (chapters, name) = (chapters.as_deref(), &case.name);
        let mut filled = SegmentBoundsByType::from_entries(bounds.clone());
        fill_from_chapters(&mut filled, chapters, *runtime_ms);
        assert_eq!(entries_of(&filled), case.expected.filled, "comblé — {name}");
        assert_eq!(
            meaningful_chapter_starts(chapters),
            case.expected.starts,
            "débuts — {name}"
        );
        let mut refined = SegmentBoundsByType::from_entries(bounds.clone());
        refine_outro_with_chapters(&mut refined, chapters, *runtime_ms);
        assert_eq!(entries_of(&refined), case.expected.refined, "affiné — {name}");
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GuardInput {
    bounds: Entries,
    runtime_ms: f64,
}

#[test]
fn the_claim_guard_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<GuardInput, Entries>("playback/segments.claimGuards.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let mut bounds = SegmentBoundsByType::from_entries(case.input.bounds.clone());
        apply_claim_guards(&mut bounds, case.input.runtime_ms);
        assert_eq!(entries_of(&bounds), case.expected, "{}", case.name);
    }
}
