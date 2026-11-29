//! La règle « vu → sorti de Ma liste » (D-50), cas par cas.

use serde_json::{Value, json};

use super::*;

fn item(value: Value) -> MediaItem {
    serde_json::from_value(value).expect("titre de test")
}

fn episode(season: i32, index: i32, played: bool) -> MediaItem {
    item(json!({
        "Id": format!("s{season}e{index}"), "Name": "Épisode", "Type": "Episode",
        "ParentIndexNumber": season, "IndexNumber": index, "UserData": { "Played": played },
    }))
}

#[test]
fn a_watched_movie_leaves_the_list_an_unwatched_one_stays() {
    let seen =
        item(json!({ "Id": "m", "Name": "Film", "Type": "Movie", "UserData": { "Played": true, "Likes": true } }));
    let started = item(json!({ "Id": "m", "Name": "Film", "Type": "Movie",
        "UserData": { "Played": false, "PlaybackPositionTicks": 10, "Likes": true } }));
    assert_eq!(title_fate(&seen), WatchlistFate::Retire);
    assert_eq!(title_fate(&started), WatchlistFate::Keep);
    assert!(in_watchlist(&seen));
}

#[test]
fn a_series_with_every_regular_episode_watched_leaves_specials_do_not_count() {
    let episodes = [
        episode(0, 1, false),
        episode(1, 1, true),
        episode(1, 2, true),
        episode(2, 1, true),
    ];
    assert_eq!(series_fate(&episodes), WatchlistFate::Retire);
}

#[test]
fn one_episode_left_is_shown_in_place_of_the_series() {
    let episodes = [
        episode(1, 1, true),
        episode(1, 2, true),
        episode(2, 1, false),
        episode(0, 3, false),
    ];
    match series_fate(&episodes) {
        WatchlistFate::ShowEpisode(left) => assert_eq!(left.id, "s2e1"),
        other => panic!("attendu l'épisode restant, reçu {other:?}"),
    }
}

#[test]
fn several_episodes_left_keep_the_series() {
    let episodes = [episode(1, 1, true), episode(1, 2, false), episode(2, 1, false)];
    assert_eq!(series_fate(&episodes), WatchlistFate::Keep);
}

#[test]
fn a_series_without_regular_episodes_is_never_judged_watched() {
    assert_eq!(series_fate(&[]), WatchlistFate::Keep);
    assert_eq!(series_fate(&[episode(0, 1, true)]), WatchlistFate::Keep);
}

#[test]
fn only_series_near_the_end_have_their_episodes_read() {
    let series = |data: Value| item(json!({ "Id": "s", "Name": "Série", "Type": "Series", "UserData": data }));
    assert!(series_needs_episodes(&series(
        json!({ "Played": true, "UnplayedItemCount": 0 })
    )));
    assert!(series_needs_episodes(&series(json!({ "UnplayedItemCount": 1 }))));
    // Mesuré au banc : un spécial non vu compte (3 épisodes + 1 spécial = 4).
    assert!(series_needs_episodes(&series(json!({ "UnplayedItemCount": 4 }))));
    assert!(!series_needs_episodes(&series(json!({ "UnplayedItemCount": 5 }))));
    assert!(!series_needs_episodes(&series(json!({}))));
}

#[test]
fn a_watched_title_added_to_the_list_starts_over() {
    let movie = item(json!({ "Id": "m", "Name": "Film", "Type": "Movie", "UserData": { "Played": true } }));
    assert!(watched_on_add(&movie, None));
    let series = item(json!({ "Id": "s", "Name": "Série", "Type": "Series", "UserData": {} }));
    assert!(watched_on_add(&series, Some(&[episode(1, 1, true)])));
    assert!(!watched_on_add(
        &series,
        Some(&[episode(1, 1, true), episode(1, 2, false)])
    ));
    assert!(!watched_on_add(&series, None));
}

#[test]
fn the_signature_changes_when_an_episode_is_watched() {
    let before = item(json!({ "Id": "s", "Name": "S", "Type": "Series", "UserData": { "UnplayedItemCount": 2 } }));
    let after = item(json!({ "Id": "s", "Name": "S", "Type": "Series", "UserData": { "UnplayedItemCount": 1 } }));
    assert_ne!(series_signature(&before), series_signature(&after));
    assert_eq!(series_signature(&before), series_signature(&before.clone()));
}
