//! « Affiner » en direct : la pile tirée de la bibliothèque, les verdicts gardés.

use serde_json::{Value, json};

use super::*;

fn item(id: &str, kind: &str, tmdb: Option<&str>, played: bool, favorite: bool) -> MediaItem {
    let mut value = json!({
        "Id": id, "Name": format!("Titre {id}"), "Type": kind, "ProductionYear": 2015,
        "Genres": ["Drame"], "CommunityRating": 7.1,
        "UserData": { "Played": played, "IsFavorite": favorite },
    });
    if let Some(tmdb) = tmdb {
        value["ProviderIds"] = json!({ "Tmdb": tmdb });
    }
    serde_json::from_value(value).unwrap()
}

#[test]
fn a_library_title_becomes_a_card_with_its_tmdb_key() {
    let card = direct_card(&item("a", "Movie", Some("603"), false, false)).unwrap();
    assert_eq!(card["key"], "movie:603");
    assert_eq!(card["mediaType"], "movie");
    assert_eq!(card["tmdbId"], 603);
    assert_eq!(card["jellyfinItemId"], "a");
    assert_eq!(card["genres"], json!(["Drame"]));
    assert_eq!(card["source"], "taste");
    assert_eq!(
        direct_card(&item("s", "Series", Some("1399"), false, false)).unwrap()["key"],
        "tv:1399"
    );
    // Sans identité TMDB, pas de carte : sa clé en dépend.
    assert!(direct_card(&item("b", "Movie", None, false, false)).is_none());
}

#[test]
fn the_deck_skips_seen_loved_judged_dismissed_and_shown_titles() {
    let items = [
        item("seen", "Movie", Some("1"), true, false),
        item("loved", "Movie", Some("2"), false, true),
        item("judged", "Movie", Some("3"), false, false),
        item("dismissed", "Movie", Some("4"), false, false),
        item("shown", "Movie", Some("5"), false, false),
        item("fresh", "Movie", Some("6"), false, false),
        item("other", "Series", Some("7"), false, false),
    ];
    let judged = vec![("movie:3".to_owned(), SwipeVerdict::Skip)];
    let deck = direct_deck(&items, &judged, &["movie:4".to_owned()], &["movie:5".to_owned()], 20);
    let keys: Vec<&str> = deck.iter().filter_map(|card| card["key"].as_str()).collect();
    assert_eq!(keys, ["movie:6", "tv:7"]);
    assert_eq!(direct_deck(&items, &judged, &[], &[], 1).len(), 1);
}

#[test]
fn verdicts_are_kept_in_order_and_an_undo_removes_one() {
    let first = with_verdict(&[], "movie:1", Some(SwipeVerdict::Like));
    let second = with_verdict(&read_verdicts(Some(&first)), "tv:2", Some(SwipeVerdict::Dislike));
    let third = with_verdict(&read_verdicts(Some(&second)), "movie:1", Some(SwipeVerdict::Superlike));
    let kept = read_verdicts(Some(&third));
    assert_eq!(
        kept,
        [
            ("tv:2".to_owned(), SwipeVerdict::Dislike),
            ("movie:1".to_owned(), SwipeVerdict::Superlike)
        ]
    );
    let counts = tally(&kept);
    assert_eq!(
        (counts.like, counts.superlike, counts.dislike, counts.skip),
        (0.0, 1.0, 1.0, 0.0)
    );
    let undone = with_verdict(&kept, "tv:2", None);
    assert_eq!(
        read_verdicts(Some(&undone)),
        [("movie:1".to_owned(), SwipeVerdict::Superlike)]
    );
    // Un document illisible ne vaut rien de jugé.
    assert!(read_verdicts(Some(&json!({ "verdicts": "?" }))).is_empty());
    assert!(read_verdicts(None).is_empty());
}

#[test]
fn the_back_of_a_card_says_its_runtime_or_its_seasons() {
    let mut movie = item("m", "Movie", Some("1"), false, false);
    movie.run_time_ticks = Some(6_720_000_000);
    movie.overview = Some("Un film.".to_owned());
    let details = direct_details(&movie);
    assert_eq!(details["runtimeMinutes"], 11.0);
    assert_eq!(details["overview"], "Un film.");
    assert_eq!(details["seasons"], Value::Null);
    let mut series = item("s", "Series", Some("2"), false, false);
    series.child_count = Some(3);
    assert_eq!(direct_details(&series)["seasons"], 3);
}
