//! La reprise, l'heure de fin et le choix de la saison, éprouvés seuls puis
//! contre le TypeScript (cas communs).

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::parity;
use crate::playback::trickplay::testing::assert_json;

const HOUR: f64 = 3_600.0 * 10_000_000.0;

fn item(kind: &str, run_time_ticks: Option<f64>, position_ticks: f64, played_percentage: Option<f64>) -> TrackingItem {
    TrackingItem {
        kind: Some(kind.to_owned()),
        run_time_ticks,
        user_data: Some(TrackingUserData {
            playback_position_ticks: Some(position_ticks),
            played_percentage,
            ..TrackingUserData::default()
        }),
        ..TrackingItem::default()
    }
}

#[test]
fn a_started_title_says_its_progress_and_what_is_left() {
    let resume = resume_state(&item("Movie", Some(2.0 * HOUR), HOUR / 2.0, None));
    assert_eq!(
        resume,
        Some(ResumeState {
            progress: 0.25,
            remaining_minutes: Some(90.0)
        })
    );
}

/// Vu le 27/12 : à 8:07 d'un film de 12:14, l'accueil disait 4 minutes et la fiche 5. Tous les écrans prennent la même règle.
#[test]
fn every_screen_says_the_same_time_left() {
    const SECOND: f64 = 10_000_000.0;
    let (runtime, position) = (734.0 * SECOND, 487.0 * SECOND);
    assert_eq!(minutes_to_go(runtime, position), Some(4.0));
    let film = json!({ "Id": "f", "Name": "F", "Type": "Movie", "RunTimeTicks": runtime as i64,
        "UserData": { "PlaybackPositionTicks": position as i64 } });
    let sheet = resume_state(&serde_json::from_value(film.clone()).unwrap()).unwrap();
    assert_eq!(sheet.remaining_minutes, Some(4.0));
    let film: crate::jellyfin::models::MediaItem = serde_json::from_value(film).unwrap();
    let home = crate::library::home::scene::time_left(&film).unwrap();
    assert_eq!((home.hours, home.minutes), (0, 4));
    let list = crate::library::account::watchlist::watch_remaining(&film);
    assert_eq!(
        serde_json::to_value(list).unwrap(),
        json!({ "kind": "minutes", "value": 4.0 })
    );
}

#[test]
fn the_time_left_goes_to_the_nearest_minute_and_never_under_one() {
    const MINUTE: f64 = 600_000_000.0;
    assert_eq!(minutes_to_go(10.0 * MINUTE, 5.5 * MINUTE), Some(5.0));
    assert_eq!(minutes_to_go(10.0 * MINUTE, 5.6 * MINUTE), Some(4.0));
    assert_eq!(minutes_to_go(10.0 * MINUTE, 10.0 * MINUTE - 1.0), Some(1.0));
    assert_eq!(minutes_to_go(10.0 * MINUTE, 10.0 * MINUTE), None);
    assert_eq!(minutes_to_go(0.0, 0.0), None);
    assert_eq!(minutes_to_go(f64::NAN, 1.0), None);
}

#[test]
fn nothing_to_resume_when_not_started_watched_to_the_credits_or_a_series() {
    assert_eq!(resume_state(&item("Movie", Some(HOUR), 0.0, None)), None);
    assert_eq!(resume_state(&item("Movie", Some(HOUR), HOUR * 0.995, None)), None);
    assert_eq!(resume_state(&item("Series", Some(HOUR), HOUR / 2.0, None)), None);
}

#[test]
fn without_a_runtime_the_percentage_of_jellyfin_and_no_minutes() {
    let resume = resume_state(&item("Episode", None, 10.0, Some(40.0)));
    assert_eq!(
        resume,
        Some(ResumeState {
            progress: 0.4,
            remaining_minutes: None
        })
    );
    assert_eq!(
        serde_json::to_string(&resume).ok().as_deref(),
        Some(r#"{"progress":0.4,"remainingMinutes":null}"#)
    );
}

#[test]
fn the_end_is_now_plus_what_is_left_or_nothing_under_a_minute() {
    let film = item("Movie", Some(2.0 * HOUR), HOUR / 2.0, None);
    assert_eq!(playback_ends_at(&film, 1_000_000.0), Some(1_000_000.0 + 5_400_000.0));
    assert_eq!(
        playback_ends_at(&item("Movie", Some(HOUR), HOUR - 600_000_000.0, None), 0.0),
        None
    );
    assert_eq!(playback_ends_at(&item("Series", Some(HOUR), 0.0, None), 0.0), None);
    assert_eq!(playback_ends_at(&item("Movie", None, 0.0, None), 0.0), None);
}

fn season(index: f64, played: bool, percentage: Option<f64>) -> TrackingItem {
    TrackingItem {
        id: format!("season-{index}"),
        index_number: Some(index),
        user_data: Some(TrackingUserData {
            played: Some(played),
            played_percentage: percentage,
            ..TrackingUserData::default()
        }),
        ..TrackingItem::default()
    }
}

fn pending(seasons: Vec<TrackingItem>, provisional: Option<bool>) -> TrackingSeasonSelection {
    resolve_season_selection(&SeasonSelectionInput {
        seasons: Some(seasons),
        watch_pending: Some(true),
        provisional,
        ..SeasonSelectionInput::default()
    })
}

#[test]
fn while_the_watch_state_is_awaited_the_guessed_season_shows_never_the_specials() {
    // Spéciaux, puis trois saisons dont la première est vue : la suivante.
    let seasons = vec![
        season(0.0, false, None),
        season(1.0, true, None),
        season(2.0, false, None),
        season(3.0, false, None),
    ];
    let shown = pending(seasons.clone(), None);
    assert_eq!(shown.season_id.as_deref(), Some("season-2"));
    assert_eq!(shown.provisional_season_id.as_deref(), Some("season-2"));
    // Sans provisoire (téléviseur) : rien à montrer, mais quoi précharger.
    let hidden = pending(seasons, Some(false));
    assert_eq!(hidden.season_id, None);
    assert_eq!(hidden.provisional_season_id.as_deref(), Some("season-2"));
    assert_eq!(
        serde_json::to_string(&hidden).ok().as_deref(),
        Some(r#"{"provisionalSeasonId":"season-2"}"#)
    );
}

#[test]
fn the_guess_follows_the_last_started_season_not_the_first_gap() {
    let skipped = vec![
        season(0.0, false, None),
        season(1.0, true, None),
        season(2.0, false, Some(90.0)),
        season(3.0, false, Some(40.0)),
        season(4.0, false, None),
    ];
    assert_eq!(
        pending(skipped, None).provisional_season_id.as_deref(),
        Some("season-3")
    );
    // Tout est vu : la première, comme l'état « terminée » le décidera.
    let all = vec![
        season(0.0, false, None),
        season(1.0, true, None),
        season(2.0, true, None),
    ];
    assert_eq!(pending(all, None).provisional_season_id.as_deref(), Some("season-1"));
}

#[test]
fn the_neighbours_of_a_season_are_the_next_then_the_previous() {
    let seasons = [
        season(1.0, false, None),
        season(2.0, false, None),
        season(3.0, false, None),
    ];
    assert_eq!(
        adjacent_season_ids(Some(&seasons), Some("season-2")),
        ["season-3", "season-1"]
    );
    assert_eq!(adjacent_season_ids(Some(&seasons), Some("season-1")), ["season-2"]);
    assert!(adjacent_season_ids(Some(&seasons), Some("season-9")).is_empty());
    assert!(adjacent_season_ids(None, Some("season-1")).is_empty());
}

#[test]
fn the_resume_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<TrackingItem, Value>("playback/tracking.resumeState.cases.json");
    assert!(cases.len() >= 300, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_json(&resume_state(&case.input), &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct EndsAtInput {
    item: TrackingItem,
    now: f64,
}

#[test]
fn the_end_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<EndsAtInput, Value>("playback/tracking.endsAt.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        let end = playback_ends_at(&case.input.item, case.input.now).map(|time| json!({ "time": time }));
        assert_json(&end, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeasonInput {
    #[serde(flatten)]
    selection: SeasonSelectionInput,
    adjacent_to: Option<String>,
}

#[test]
fn the_season_selection_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<SeasonInput, Value>("playback/tracking.seasonSelection.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        let SeasonInput { selection, adjacent_to } = &case.input;
        let actual = json!({
            "selection": resolve_season_selection(selection),
            "adjacent": adjacent_season_ids(selection.seasons.as_deref(), adjacent_to.as_deref()),
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}
