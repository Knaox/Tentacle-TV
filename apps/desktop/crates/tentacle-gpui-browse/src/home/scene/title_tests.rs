use super::*;

pub(crate) fn card(id: &str, kind: &str, at: i64) -> CardModel {
    let item = serde_json::json!({
        "Id": id, "Name": format!("Titre {id}"), "Type": kind, "SeriesName": "La série", "SeriesId": "s",
        "ParentIndexNumber": 1, "IndexNumber": 3, "RunTimeTicks": 6_000_000_000_i64,
        "UserData": { "PlaybackPositionTicks": at, "PlayedPercentage": 50.0 },
    });
    let model = serde_json::json!({
        "key": id, "item": item, "markers": { "statuses": [] }, "markersEmpty": true, "markerLabelParts": [],
        "listTargetId": id, "banner": null, "poster": null, "logo": null, "bannerUrl": "small", "posterUrl": null,
        "logoUrl": null, "bannerHaloUrl": null, "watchStatus": "in_progress", "progressPercent": 50.0,
        "qualityBadges": null, "latestCaption": null, "episodeCode": null, "detailQuery": "",
    });
    serde_json::from_value(model).expect("une carte")
}

pub(crate) fn slide(id: &str) -> HeroSlide {
    let card = card(id, "Movie", 0);
    let text = serde_json::json!({
        "eyebrow": {}, "displayName": format!("Bandeau {id}"), "year": 2019, "officialRating": null,
        "communityRating": null, "runtime": null, "genres": [], "progressPercent": null, "episodeCode": null,
        "play": { "kind": "watch", "id": id }, "detailId": id,
    });
    HeroSlide {
        item: card.item.clone(),
        image_url: Some(format!("wide-{id}")),
        halo_url: None,
        logo_url: None,
        text: serde_json::from_value(text).expect("un texte"),
        card,
        reco_key: None,
    }
}

#[test]
fn what_is_left_is_never_zero_and_stops_at_the_end() {
    const MINUTE: i64 = 600_000_000;
    assert_eq!(minutes_left(100 * MINUTE, 40 * MINUTE), Some((1, 0)));
    assert_eq!(minutes_left(100 * MINUTE, 100 * MINUTE - 1), Some((0, 1)));
    assert_eq!(minutes_left(100 * MINUTE, 100 * MINUTE), None);
    assert_eq!(minutes_left(10 * MINUTE, 12 * MINUTE), None);
}

#[test]
fn the_strip_shows_what_was_started_and_the_scene_opens_on_the_banner() {
    let resume = [card("a", "Movie", 5), card("b", "Episode", 5)];
    let titles = SceneTitles::of(&resume, &[slide("c"), slide("a")], false, |_| Some("big".into()));
    assert_eq!(titles.strip.len(), 2);
    assert_eq!(titles.first().map(|title| title.id.as_str()), Some("c"));
    // « a » est aussi au bandeau : son grand décor vient de lui ; « b » a le sien, demandé à part.
    assert_eq!(titles.strip[0].backdrop.as_deref(), Some("wide-a"));
    assert_eq!(titles.strip[1].backdrop.as_deref(), Some("big"));
    assert_eq!(
        (titles.strip[1].name.as_str(), titles.strip[1].detail_id.as_str()),
        ("La série", "s")
    );
    assert!(titles.turns_apart());
}

#[test]
fn nothing_started_the_banner_fills_the_strip() {
    let titles = SceneTitles::of(&[], &[slide("c"), slide("d")], false, |_| None);
    assert_eq!(titles.strip, titles.turning);
    assert!(!titles.turns_apart());
    let alone = SceneTitles::of(&[], &[slide("c")], true, |_| None);
    assert!(alone.strip.is_empty() && !alone.is_empty());
    assert!(SceneTitles::default().is_empty());
}

#[test]
fn the_banner_turns_and_comes_back_from_the_strip() {
    let titles = SceneTitles::of(&[card("a", "Movie", 5)], &[slide("c"), slide("d")], false, |_| None);
    let next = |id: &str, delta| titles.turned(id, delta).map(|title| title.id.clone());
    assert_eq!(next("c", 1).as_deref(), Some("d"));
    assert_eq!(next("c", -1).as_deref(), Some("d"));
    assert_eq!(next("a", 1).as_deref(), Some("c"));
}

#[test]
fn a_banner_set_to_resume_follows_the_strip() {
    // Le bandeau montre encore « a », fini depuis : la bande fait foi.
    let resume = [card("b", "Movie", 5), card("c", "Movie", 5)];
    let titles = SceneTitles::of(&resume, &[slide("a"), slide("b")], true, |_| None);
    assert_eq!(titles.first().map(|title| title.id.as_str()), Some("b"));
    assert!(!titles.turns_apart() && titles.find("a").is_none());
}
