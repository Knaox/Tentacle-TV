//! Le panneau « Épisodes », par la porte, dans les deux modes.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::playback::door_net_testing::{Mode, both_modes};
use crate::playback::watch::runtime_label;

fn episode(id: &str, number: i64, name: &str, user_data: Value) -> Value {
    json!({ "Id": id, "Type": "Episode", "Name": name, "SeriesId": "serie1", "SeasonId": "saison2",
        "ParentIndexNumber": 2, "IndexNumber": number, "RunTimeTicks": 27_000_000_000_i64,
        "ImageTags": { "Primary": "t" }, "UserData": user_data })
}

fn answer_series(mode: &Mode) {
    let seasons = json!({ "Items": [
        { "Id": "saison1", "Name": "Saison 1", "IndexNumber": 1 },
        { "Id": "saison2", "Name": "Saison 2", "IndexNumber": 2 },
    ] });
    mode.answer(HttpMethod::Get, "/Shows/serie1/Seasons", 200, &seasons.to_string());
    let episodes = json!({ "Items": [
        episode("ep1", 1, "Un", json!({ "Played": true, "PlayedPercentage": 100.0 })),
        episode("ep2", 2, "Deux", json!({ "Played": false, "PlayedPercentage": 41.5 })),
        { "Id": "ep3", "Type": "Episode", "Name": "Trois", "ParentIndexNumber": 2, "IndexNumber": 3 },
    ] });
    mode.answer(HttpMethod::Get, "/Shows/serie1/Episodes", 200, &episodes.to_string());
}

fn panel(mode: &Mode, season: Option<&str>) -> Value {
    mode.ask(
        json!({ "type": "watchEpisodes", "seriesId": "serie1", "seasonId": season,
        "playingItemId": "ep2", "playingSeasonId": "saison2" }),
    )
}

#[test]
fn the_panel_opens_on_the_season_being_watched() {
    for mode in both_modes() {
        answer_series(&mode);
        let panel = panel(&mode, None);
        assert_eq!(panel["seasonId"], "saison2", "{}", mode.name);
        assert_eq!(panel["seasons"][0]["selected"], false);
        assert_eq!(
            panel["seasons"][1],
            json!({ "id": "saison2", "name": "Saison 2", "selected": true, "playing": true, "number": 2.0,
                "ownName": null, "episodeCount": null, "watched": false })
        );
        let rows = panel["episodes"].as_array().cloned().unwrap_or_default();
        assert_eq!(rows.len(), 3);
        // Vu : la coche, plus de barre ; entamé : sa part ; jamais ouvert : rien.
        assert_eq!(
            (rows[0]["watched"].clone(), rows[0]["progressPercent"].clone()),
            (json!(true), Value::Null)
        );
        assert_eq!(
            (rows[1]["watched"].clone(), rows[1]["progressPercent"].clone()),
            (json!(false), json!(41.5))
        );
        assert_eq!(
            (rows[2]["watched"].clone(), rows[2]["progressPercent"].clone()),
            (json!(false), Value::Null)
        );
        assert_eq!(rows[1]["playing"], true);
        assert_eq!(rows[0]["playing"], false);
        assert_eq!(rows[1]["code"], "S02E02");
        assert_eq!(rows[1]["runtime"], "45min");
        assert!(rows[2]["runtime"].is_null());
        let image = rows[1]["imageUrl"].as_str().unwrap_or_default();
        assert!(
            image.contains("/Items/ep2/Images/Primary?maxWidth=240&quality=80"),
            "{image}"
        );
        // Sans image, pas d'adresse (jamais une vignette cassée).
        assert!(rows[2]["imageUrl"].is_null());
        // La saison montrée est demandée à Jellyfin, sans les sources des épisodes.
        let asked = mode
            .sent_lines()
            .into_iter()
            .find(|line| line.contains("/Shows/serie1/Episodes"));
        let asked = asked.unwrap_or_default();
        assert!(asked.contains("seasonId=saison2"), "{asked}");
        assert!(!asked.contains("MediaSources"), "{asked}");
    }
}

#[test]
fn another_season_is_shown_on_demand_and_an_unknown_one_falls_back() {
    let [mode, _] = both_modes();
    answer_series(&mode);
    let other = panel(&mode, Some("saison1"));
    assert_eq!(other["seasonId"], "saison1");
    assert_eq!(other["seasons"][0]["selected"], true);
    // La saison en lecture reste marquée, même quand une autre est montrée.
    assert_eq!(other["seasons"][1]["playing"], true);
    assert_eq!(other["seasons"][1]["selected"], false);
    let unknown = panel(&mode, Some("ailleurs"));
    assert_eq!(unknown["seasonId"], "saison2");
}

#[test]
fn a_series_id_that_is_not_an_id_never_reaches_jellyfin() {
    let [mode, _] = both_modes();
    let reply = mode.host.ask(json!({ "domain": "playback", "type": "watchEpisodes",
        "seriesId": "../Users", "playingItemId": "ep2" }));
    assert_eq!(reply["status"], "refused");
    assert_eq!(reply["code"], "invalid_item_id");
    assert!(mode.sent_lines().is_empty());
}

#[test]
fn a_runtime_is_said_in_hours_and_minutes() {
    assert_eq!(runtime_label(Some(27_000_000_000.0)).as_deref(), Some("45min"));
    assert_eq!(runtime_label(Some(39_000_000_000.0)).as_deref(), Some("1h 05min"));
    assert_eq!(runtime_label(Some(0.0)), None);
    assert_eq!(runtime_label(None), None);
    // Plus de trente jours : une donnée fausse.
    assert_eq!(runtime_label(Some(30.0 * 86_400.0 * 10_000_000.0 + 10_000_000.0)), None);
}
