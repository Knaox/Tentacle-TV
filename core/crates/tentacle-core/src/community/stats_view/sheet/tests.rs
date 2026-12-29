//! La page composée : chaque phrase attendue, et le silence d'une section qui n'a rien à dire.

use serde_json::{Value, json};

use super::{Writer, compose};
use crate::community::stats_view::format::StatsLocale;

/// La page, telle qu'elle traverse la porte.
fn sheet(stats: &Value) -> Value {
    let writer = Writer {
        stats,
        locale: StatsLocale::Fr,
        offset_minutes: 120,
        poster: &|id, tag, width, _| Some(format!("{id}@{width}{}", tag.unwrap_or_default())),
    };
    serde_json::to_value(compose(&writer, &[Some("affiche".to_owned())])).unwrap()
}

fn viewer() -> Value {
    let mut grid = vec![0.0; 168];
    grid[4 * 24 + 20] = 3600.0;
    grid[4 * 24 + 21] = 3600.0;
    json!({
        "period": "year", "timeZone": "Europe/Paris", "hasHistory": true,
        "measuredSince": "2026-09-25T23:30:00.000Z",
        "totals": { "seconds": 90_000, "measuredSeconds": 80_000, "estimatedSeconds": 10_000, "movies": 2, "episodes": 5, "series": 1, "activeDays": 4 },
        "timeline": { "unit": "month", "undatedSeconds": 0, "buckets": [
            { "key": "2026-08", "measuredSeconds": 0, "estimatedSeconds": 0 },
            { "key": "2026-09", "measuredSeconds": 80_000, "estimatedSeconds": 10_000 },
        ] },
        "rhythm": { "grid": grid },
        "split": { "movieSeconds": 60_000, "seriesSeconds": 30_000, "animeSeconds": 0 },
        "genres": [{ "key": "878", "label": "Science-fiction", "seconds": 45_000, "share": 0.5 }],
        "origins": { "countries": [{ "key": "JP", "label": "Japon", "seconds": 45_000, "share": 0.5 }], "otherShare": 0.002, "unknownShare": 0.1 },
        "listening": { "versions": { "original": 0.5, "local": 0.5, "otherDubs": 0 }, "languages": [], "otherShare": 0, "knownSeconds": 7200, "since": "2026-09-26T10:00:00.000Z" },
        "decades": [{ "decade": 1990, "seconds": 3600 }],
        "devices": [{ "device": "other", "client": "Infuse", "seconds": 100 }],
        "moviesOrder": "preference",
        "movies": [
            { "id": "a", "name": "Alien", "kind": "movie", "seconds": 7000, "episodes": 0, "viewings": 2, "rating": 7.5, "primaryTag": "t", "lastPlayedAt": "2026-09-26T20:00:00.000Z" },
            { "id": "b", "name": "Brazil", "kind": "movie", "seconds": 30, "episodes": 0, "viewings": 2, "rating": null },
        ],
        "topSeries": [{ "id": "c", "name": "Severance", "kind": "series", "seconds": 7200, "episodes": 5, "viewings": 0, "rating": null, "verdict": "superlike" }],
        "people": { "actors": [{ "tmdbId": 9, "name": "Ada", "profilePath": "/a.jpg", "role": "actor", "titles": 3 }], "directors": [] },
        "records": {
            "biggestDay": { "date": "2026-09-26", "seconds": 7200 }, "longestStreak": { "days": 1, "from": "2026-09-26", "to": "2026-09-26" },
            "binge": null, "longestSession": { "title": "Alien", "seconds": 30, "date": "2026-09-26" },
        },
        "taste": {
            "available": true, "computedAt": null, "animeShare": 0.01,
            "loved": [{ "key": "movie:1", "title": "Dune", "jellyfinId": null, "reasons": ["rating", "favorite", "rewatch"], "rating": 9 }],
            "signals": { "ratings": 1200, "ratingAverage": 7.25, "superlikes": 0 }, "potential": { "count": 3 },
        },
    })
}

#[test]
fn a_year_is_told_with_its_figures_and_its_source() {
    let page = sheet(&viewer());
    assert_eq!(
        (&page["hero"], &page["heroUnit"]["key"]),
        (&json!("25"), &json!("stats:unitHours"))
    );
    assert_eq!(
        page["figures"][1],
        json!({ "key": "episodes", "value": "5", "label": { "key": "stats:kpiEpisodes", "values": { "count": 5.0 } } })
    );
    // Un jour et une heure ; mesuré et estimé, depuis le 26 (à Paris), pas le 25 (à Londres).
    assert_eq!(page["figuresNote"][0]["key"], "stats:heroDays");
    assert_eq!(page["figuresNote"][1]["key"], "stats:sourceMixed");
    assert_eq!(page["figuresNote"][1]["values"]["date"]["values"]["day"], 26.0);
    assert_eq!(page["steps"], json!([0.0, 1.0]));
    assert_eq!(page["waiting"], 3.0);
}

#[test]
fn the_frieze_and_the_week_say_when() {
    let page = sheet(&viewer());
    let frieze = &page["frieze"];
    assert_eq!(frieze["title"]["key"], "stats:friezeTitle_year");
    assert_eq!(frieze["first"], 1);
    let step = &frieze["steps"][1];
    assert_eq!(
        (&step["height"], &step["names"], &step["picture"]),
        (&json!(1.0), &json!("Alien"), &json!("a@96"))
    );
    assert_eq!(step["day"][0]["key"], "stats:dateMonth");
    assert_eq!(frieze["steps"][0]["time"]["key"], "stats:noViewing");
    let rhythm = &page["rhythm"];
    assert_eq!(rhythm["title"]["values"]["weekday"]["key"], "stats:weekday_4");
    assert_eq!(rhythm["week"][4][10], json!({ "level": 1.0, "time": "2 h" }));
    assert_eq!(rhythm["week"].as_array().unwrap().len(), 7);
}

#[test]
fn each_share_has_its_words_and_the_smallest_are_silent() {
    let page = sheet(&viewer());
    let sections = page["shares"].as_array().unwrap();
    let keys: Vec<&str> = sections.iter().filter_map(|section| section["key"].as_str()).collect();
    assert_eq!(keys, ["genres", "split", "decades", "listening", "origins", "devices"]);
    let origins: Vec<&str> = sections[4]["bars"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|bar| bar["key"].as_str())
        .collect();
    assert_eq!(origins, ["JP", "unknown"]);
    // À égalité, la première des versions l'emporte ; celle qui n'existe pas ne se montre pas.
    assert_eq!(sections[3]["note"]["key"], "stats:listeningHeadline_local");
    assert_eq!(sections[3]["versions"].as_array().unwrap().len(), 2);
    assert_eq!(sections[5]["bars"][0]["label"], "Infuse");
}

#[test]
fn a_title_says_the_opinion_first_and_a_record_is_not_a_trial() {
    let page = sheet(&viewer());
    let movies = &page["titles"][0];
    assert_eq!(movies["title"]["key"], "stats:moviesFavoritesTitle");
    assert_eq!(
        movies["titles"][0]["note"],
        json!([{ "key": "stats:reason_rating", "values": { "rating": "7,5" } }, "1 h 56"])
    );
    assert_eq!(movies["titles"][0]["poster"], "a@300t");
    assert_eq!(movies["titles"][1]["note"][0]["key"], "stats:viewings");
    assert_eq!(page["titles"][1]["titles"][0]["note"][1]["values"]["count"], 5.0);
    assert_eq!(page["records"].as_array().unwrap().len(), 1);
    let loved = &page["taste"]["loved"][0];
    assert_eq!((&loved["id"], &loved["poster"]), (&json!(null), &json!("affiche")));
    assert_eq!(loved["note"].as_array().unwrap().len(), 2);
    assert_eq!(page["taste"]["signals"][0][0], "1\u{202f}200");
}

#[test]
fn an_older_server_and_a_silent_period_invent_nothing() {
    let mut old = viewer();
    for field in ["origins", "listening", "moviesOrder"] {
        old.as_object_mut().unwrap().remove(field);
    }
    let page = sheet(&old);
    assert_eq!(page["titles"][0]["note"]["key"], "stats:moviesHint_recent");
    assert_eq!(page["titles"][0]["titles"][0]["note"][0]["key"], "stats:movieSeenOn");
    assert_eq!(page["shares"].as_array().unwrap().len(), 4);

    let page = sheet(&json!({ "period": "30d", "hasHistory": true, "totals": { "seconds": 0 } }));
    assert_eq!(
        (&page["empty"], &page["figures"], &page["shares"]),
        (&json!(true), &json!([]), &json!([]))
    );
    assert_eq!(page["rhythm"]["note"]["key"], "stats:rhythmEmpty");

    // Une piste relevée, trop peu de séances : on dit depuis quand, jamais une part.
    let mut thin = viewer();
    thin["listening"] = json!({ "versions": null, "languages": [], "since": "2026-09-26T10:00:00.000Z" });
    let listening = sheet(&thin)["shares"][3].clone();
    assert_eq!(
        (&listening["bars"], &listening["foot"]["key"]),
        (&json!([]), &json!("stats:listeningPending"))
    );
}
