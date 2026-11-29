//! Le bandeau de la mini-carte : les cas de `previewInfo.test.ts` et `PreviewInfoLines.test.tsx`.

use serde_json::{Value, json};

use super::preview_panel::{PreviewLine, preview_lines, preview_progress_of, preview_rating_of};
use crate::jellyfin::models::MediaItem;

fn item(value: Value) -> MediaItem {
    serde_json::from_value(value).expect("un titre lisible")
}

#[test]
fn la_classification_sans_le_pays() {
    assert_eq!(preview_rating_of(Some("FR-12")).as_deref(), Some("12"));
    assert_eq!(preview_rating_of(Some("PG-13")).as_deref(), Some("PG-13"));
    assert_eq!(preview_rating_of(Some("TV-MA")).as_deref(), Some("TV-MA"));
    assert_eq!(preview_rating_of(Some("NR")), None);
    assert_eq!(preview_rating_of(Some("Not Rated")), None);
    assert_eq!(preview_rating_of(None), None);
}

#[test]
fn une_serie_dit_ses_faits_puis_ses_genres() {
    let series = item(json!({
        "Id": "s", "Name": "Breaking Bad", "Type": "Series", "ProductionYear": 2008,
        "OfficialRating": "FR-16", "CommunityRating": 9.04, "ChildCount": 3,
        "Genres": ["Drame", "Crime", "Thriller", "Western"]
    }));
    let (first, last) = preview_lines(&series);
    let Some(PreviewLine::Facts(facts)) = first else {
        panic!("les faits d'abord")
    };
    assert_eq!(facts.year, Some(2008));
    assert_eq!(facts.rating.as_deref(), Some("16"));
    assert_eq!(facts.community.as_deref(), Some("9.0"));
    assert_eq!((facts.seasons, facts.runtime), (Some(3), None));
    assert_eq!(
        last,
        Some(PreviewLine::Genres(vec![
            "Drame".into(),
            "Crime".into(),
            "Thriller".into()
        ]))
    );
}

#[test]
fn un_episode_commence_dit_son_code_puis_sa_progression() {
    let episode = item(json!({
        "Id": "e", "Name": "Chute libre", "Type": "Episode", "ParentIndexNumber": 1, "IndexNumber": 5,
        "ProductionYear": 2008, "RunTimeTicks": 34_800_000_000_i64,
        "UserData": { "Played": false, "PlaybackPositionTicks": 32_400_000_000_i64, "PlayedPercentage": 93.1 }
    }));
    let (first, last) = preview_lines(&episode);
    assert_eq!(
        first,
        Some(PreviewLine::Episode {
            code: "S01E05".into(),
            title: Some("Chute libre".into())
        })
    );
    let Some(PreviewLine::Progress(progress)) = last else {
        panic!("la progression")
    };
    assert_eq!((progress.watched_minutes, progress.total_minutes), (54, 58));
    assert_eq!(progress.watched, None);
}

#[test]
fn un_titre_fini_ou_pas_commence_n_a_pas_de_progression() {
    let played = item(
        json!({ "Id": "m", "Name": "M", "Type": "Movie", "RunTimeTicks": 60_000_000_000_i64,
        "UserData": { "Played": true, "PlayedPercentage": 50.0 } }),
    );
    assert!(preview_progress_of(&played).is_none());
    let fresh = item(json!({ "Id": "m", "Name": "M", "Type": "Movie", "RunTimeTicks": 60_000_000_000_i64 }));
    assert!(preview_progress_of(&fresh).is_none());
}

#[test]
fn rien_d_inconnu_ne_s_ecrit() {
    let bare = item(json!({ "Id": "x", "Name": "X", "Type": "Movie" }));
    assert_eq!(preview_lines(&bare), (None, None));
}
