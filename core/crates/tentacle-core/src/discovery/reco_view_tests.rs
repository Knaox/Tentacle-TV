//! Les tests de la vue « Pour vous » (`reco_view.rs`).

use serde_json::json;

use super::*;
use crate::discovery::reco_view_card::TMDB_IMG;

#[test]
fn row_titles_and_posters_follow_the_typescript_tables() {
    assert_eq!(reco_row_title("trending", None).key, "rowTrending");
    assert_eq!(reco_row_title("inconnue", None).key, "rowForYou");
    let liked = reco_row_title("becauseYouLiked:movie:603", Some("Matrix"));
    assert_eq!(
        (liked.key.as_str(), liked.param_name, liked.param_value.as_deref()),
        ("rowBecauseYouLiked", Some("title"), Some("Matrix"))
    );
    let image = |id: &str| format!("jf:{id}");
    assert_eq!(
        reco_poster_url(&json!({ "jellyfinItemId": "m1", "posterPath": "/p.jpg" }), image),
        Some("jf:m1".into())
    );
    assert_eq!(
        reco_poster_url(&json!({ "posterPath": "/p.jpg" }), image),
        Some(format!("{TMDB_IMG}/w342/p.jpg"))
    );
    assert_eq!(reco_poster_url(&json!({}), image), None);
    let page = json!({ "state": "ready", "rows": [
        { "key": "forYou", "items": [{ "key": "movie:1", "title": "A", "jellyfinItemId": "m1" }] },
        { "key": "trending", "items": [] }
    ] });
    let view = reco_page_view(Provider::Jellyfin, &page, image);
    assert_eq!(view.rows.len(), 1, "une rangée vide ne se montre pas");
    assert_eq!(view.rows[0].items[0].poster_url.as_deref(), Some("jf:m1"));
    assert_eq!((view.banner, view.teaser_after), (None, Some(0.0)));
}

#[test]
fn one_banner_at_a_time_and_the_first_true_wins() {
    let image = |id: &str| format!("jf:{id}");
    let row = |key: &str| json!({ "key": key, "items": [{ "key": "movie:1", "title": "A" }] });
    let banner_of = |page: Value| reco_page_view(Provider::Tentacle, &page, image).banner;
    let global = json!([row("bestOfLibrary")]);
    assert_eq!(
        banner_of(json!({ "tmdbConfigured": false, "personalized": false, "state": "cold", "rows": global })),
        Some(RecoBanner::TmdbOff)
    );
    assert_eq!(
        banner_of(json!({ "personalized": false, "state": "cold", "rows": global })),
        Some(RecoBanner::Disabled)
    );
    assert_eq!(
        banner_of(json!({ "state": "cold", "refining": true, "rows": global })),
        Some(RecoBanner::Generating)
    );
    assert_eq!(
        banner_of(json!({ "state": "cold", "rows": global })),
        Some(RecoBanner::Cold)
    );
    assert_eq!(
        banner_of(json!({ "state": "ready", "exploring": true, "rows": global })),
        Some(RecoBanner::Exploring)
    );
    assert_eq!(
        banner_of(json!({ "state": "warming", "rows": global })),
        Some(RecoBanner::Warming)
    );
    assert_eq!(
        banner_of(json!({ "state": "ready", "generating": true, "rows": global })),
        Some(RecoBanner::Generating)
    );
    let personal = json!([row("forYou"), row("bestOfLibrary")]);
    assert_eq!(
        banner_of(json!({ "state": "ready", "generating": true, "refining": true, "rows": personal })),
        Some(RecoBanner::Preliminary)
    );
    assert_eq!(banner_of(json!({ "state": "ready", "rows": personal })), None);
}

#[test]
fn for_you_hides_trending_under_its_head_and_places_the_refine_teaser() {
    let image = |id: &str| format!("jf:{id}");
    let row = |key: &str| json!({ "key": key, "items": [{ "key": "movie:1", "title": "A", "exploration": true }] });
    let page = json!({ "state": "ready", "rows": [row("trendingNow"), row("forYou"), row("trending")] });
    let view = reco_page_view(Provider::Tentacle, &page, image);
    let shown: Vec<&str> = view.rows.iter().filter(|r| r.for_you).map(|r| r.key.as_str()).collect();
    assert_eq!(
        shown,
        ["trendingNow", "forYou"],
        "« Tendances » ne paraît pas deux fois"
    );
    assert_eq!(view.rows.len(), 3, "l'accueil garde la rangée entière");
    assert_eq!(view.teaser_after, Some(1.0));
    assert!(view.rows[0].items[0].exploration);
    let off = json!({ "personalized": false, "rows": [row("bestOfLibrary")] });
    assert_eq!(reco_page_view(Provider::Tentacle, &off, image).teaser_after, None);
    let building = json!({ "generating": true, "rows": [] });
    assert!(reco_page_view(Provider::Tentacle, &building, image).generating);
}
