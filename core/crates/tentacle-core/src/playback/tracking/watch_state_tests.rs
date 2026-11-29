//! L'état de visionnage et l'épisode suivant, éprouvés seuls puis contre le
//! TypeScript (cas communs).

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::parity;
use crate::playback::trickplay::testing::assert_json;

const TICKS_PER_MINUTE: f64 = 600_000_000.0;

#[derive(Clone, Copy, Default)]
struct Spec {
    played: bool,
    position_ticks: f64,
    played_at: Option<&'static str>,
}

fn episode(season: f64, number: f64, spec: Spec) -> TrackingItem {
    TrackingItem {
        id: format!("s{season}e{number}"),
        parent_index_number: Some(season),
        index_number: Some(number),
        user_data: Some(TrackingUserData {
            playback_position_ticks: Some(spec.position_ticks),
            played: Some(spec.played),
            played_percentage: None,
            last_played_date: spec.played_at.map(str::to_owned),
        }),
        ..TrackingItem::default()
    }
}

/// Une saison de huit épisodes, aucun vu, sauf ceux de `patch`.
fn season(patch: &[(usize, Spec)]) -> Vec<TrackingItem> {
    (1..=8)
        .map(|number| {
            let spec = patch.iter().find(|(at, _)| *at == number).map(|(_, spec)| *spec);
            episode(1.0, number as f64, spec.unwrap_or_default())
        })
        .collect()
}

fn played(played_at: Option<&'static str>) -> Spec {
    Spec {
        played: true,
        position_ticks: 0.0,
        played_at,
    }
}

/// Le genre de réponse et l'identifiant de son épisode.
fn verdict(episodes: &[TrackingItem]) -> (&'static str, String) {
    match get_next_episode(episodes) {
        TrackingNextEpisodeResult::Completed { first } => {
            ("completed", first.map(|first| first.id).unwrap_or_default())
        }
        TrackingNextEpisodeResult::Start { episode } => ("start", episode.id),
        TrackingNextEpisodeResult::Continue { episode, .. } => ("continue", episode.id),
        TrackingNextEpisodeResult::Next { episode } => ("next", episode.id),
    }
}

#[test]
fn nothing_watched_starts_with_the_first_episode() {
    assert_eq!(verdict(&season(&[])), ("start", "s1e1".to_owned()));
    assert_eq!(
        get_next_episode(&[]),
        TrackingNextEpisodeResult::Completed { first: None }
    );
}

#[test]
fn finishing_an_episode_in_the_middle_offers_the_next_one_not_the_first_gap() {
    // 1, 2, 4 et 5 jamais vus ; on regarde le 6 et on le termine → 7.
    let episodes = season(&[(6, played(Some("2026-08-29T10:00:00Z")))]);
    assert_eq!(verdict(&episodes), ("next", "s1e7".to_owned()));
    // 3 vu il y a longtemps, 6 vu aujourd'hui : c'est 6 qui commande.
    let episodes = season(&[
        (3, played(Some("2026-08-20T10:00:00Z"))),
        (6, played(Some("2026-08-29T10:00:00Z"))),
    ]);
    assert_eq!(verdict(&episodes), ("next", "s1e7".to_owned()));
}

#[test]
fn a_started_episode_wins_over_everything() {
    let started = Spec {
        played: false,
        position_ticks: 12.0 * TICKS_PER_MINUTE,
        played_at: Some("2026-08-29T11:00:00Z"),
    };
    let episodes = season(&[(2, played(Some("2026-08-29T10:00:00Z"))), (5, started)]);
    let TrackingNextEpisodeResult::Continue {
        episode,
        position_ticks,
    } = get_next_episode(&episodes)
    else {
        panic!("un épisode entamé se reprend");
    };
    assert_eq!((episode.id.as_str(), position_ticks), ("s1e5", 12.0 * TICKS_PER_MINUTE));
}

#[test]
fn the_end_of_a_season_leads_into_the_next_and_the_last_episode_completes() {
    let mut episodes = season(&[(8, played(Some("2026-08-29T10:00:00Z")))]);
    assert_eq!(verdict(&episodes), ("completed", "s1e1".to_owned()));
    episodes.push(episode(2.0, 1.0, Spec::default()));
    assert_eq!(verdict(&episodes), ("next", "s2e1".to_owned()));
}

#[test]
fn without_a_date_the_last_finished_in_order_is_the_anchor() {
    let episodes = season(&[(2, played(None)), (4, played(None))]);
    assert_eq!(verdict(&episodes), ("next", "s1e5".to_owned()));
}

#[test]
fn play_launches_an_episode_never_the_series() {
    let next = get_next_episode(&season(&[(6, played(None))]));
    assert_eq!(
        series_play_target(Some(&next)),
        TrackingSeriesPlayTarget::Episode {
            episode_id: "s1e7".to_owned()
        }
    );
    let all: Vec<(usize, Spec)> = (1..=8).map(|number| (number, played(None))).collect();
    let done = get_next_episode(&season(&all));
    assert_eq!(
        series_play_target(Some(&done)),
        TrackingSeriesPlayTarget::Rewatch {
            episode_id: "s1e1".to_owned()
        }
    );
    assert_eq!(series_play_target(None), TrackingSeriesPlayTarget::Detail);
    assert_eq!(
        series_play_target(Some(&get_next_episode(&[]))),
        TrackingSeriesPlayTarget::Detail
    );
}

#[test]
fn the_label_and_the_position_are_written_as_before() {
    let started = Spec {
        played: false,
        position_ticks: 3_725.0 * 10_000_000.0,
        played_at: None,
    };
    let next = get_next_episode(&season(&[(5, started)]));
    assert_eq!(
        get_next_episode_label(&next).as_deref(),
        Some("Continuer S01E05 — 1:02:05")
    );
    assert_eq!(format_position(754.0 * 10_000_000.0), "12:34");
    assert_eq!(format_position(0.0), "0:00");
    assert_eq!(get_next_episode_label(&get_next_episode(&[])), None);
}

#[test]
fn the_status_and_the_progress_follow_user_data() {
    assert_eq!(get_watch_status(None), TrackingWatchStatus::Unwatched);
    let item = TrackingItem {
        run_time_ticks: Some(1_000.0),
        ..episode(
            1.0,
            1.0,
            Spec {
                played: false,
                position_ticks: 255.0,
                played_at: None,
            },
        )
    };
    assert_eq!(
        get_watch_status(item.user_data.as_ref()),
        TrackingWatchStatus::InProgress
    );
    // 25,5 % s'arrondit à 26 (la demie vers le haut).
    assert_eq!(get_progress_percent(&item), 26.0);
    assert_eq!(
        serde_json::to_string(&TrackingWatchStatus::InProgress).ok().as_deref(),
        Some(r#""in_progress""#)
    );
}

#[derive(Deserialize)]
struct NextInput {
    episodes: Vec<TrackingItem>,
}

#[test]
fn the_next_episode_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<NextInput, Value>("playback/tracking.watchState.next.cases.json");
    assert!(cases.len() >= 180, "le jeu de cas communs est trop mince");
    for case in cases {
        let episodes = &case.input.episodes;
        let next = get_next_episode(episodes);
        let statuses: Vec<TrackingWatchStatus> = episodes
            .iter()
            .map(|episode| get_watch_status(episode.user_data.as_ref()))
            .collect();
        let percents: Vec<f64> = episodes.iter().map(get_progress_percent).collect();
        let actual = json!({
            "target": series_play_target(Some(&next)),
            "label": get_next_episode_label(&next),
            "next": next,
            "statuses": statuses,
            "percents": percents,
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}

#[test]
fn the_position_text_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<f64, String>("playback/tracking.watchState.position.cases.json");
    assert!(cases.len() >= 15, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(format_position(case.input), case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct CodeInput {
    season: Option<f64>,
    episode: Option<f64>,
    style: Option<EpisodeCodeStyle>,
}

#[test]
fn the_episode_code_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<CodeInput, String>("playback/tracking.watchState.code.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let CodeInput { season, episode, style } = case.input;
        assert_eq!(
            format_episode_code(season, episode, style.unwrap_or_default()),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
struct LabelInput {
    result: Option<TrackingNextEpisodeResult>,
}

#[test]
fn the_label_and_the_target_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<LabelInput, Value>("playback/tracking.watchState.label.cases.json");
    assert!(cases.len() >= 25, "le jeu de cas communs est trop mince");
    for case in cases {
        let result = case.input.result.as_ref();
        let actual = json!({
            "target": series_play_target(result),
            "label": result.and_then(get_next_episode_label),
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}
