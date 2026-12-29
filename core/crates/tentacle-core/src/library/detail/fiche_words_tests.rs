//! Les mots d'un titre : ses boutons, ses lignes. Les cas de `titleWords.ts`, `Facts.tsx` et `FicheScene.tsx`, à l'identique.
use serde_json::{Value, json};

use super::*;

fn said(text: &SearchText) -> String {
    match (&text.key, &text.text) {
        (Some(key), _) => (text.params.iter()).fold(key.clone(), |out, param| {
            format!("{out} {}={}", param.name, param.value)
        }),
        (None, text) => text.clone().unwrap_or_default(),
    }
}

fn all(texts: &[SearchText]) -> Vec<String> {
    texts.iter().map(said).collect()
}

fn fiche(kind: &str, more: Value) -> FicheView {
    let mut view = json!({ "id": "a", "kind": kind, "name": "A", "genres": [], "studios": [], "posterWide": false, "people": [],
        "cast": { "crew": [], "actors": [] },
        "userData": { "played": false, "favorite": false, "watchlist": false, "progressPercent": 0.0, "resumeAt": null } });
    view.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    serde_json::from_value(view).expect("une fiche")
}

#[test]
fn the_button_names_the_season_only_when_there_are_several() {
    let aim = |verb, at, season, episode| Aim {
        verb,
        at,
        season,
        episode,
    };
    let label = |aim: Aim<'_>, seasons| said(&play_label(&aim, seasons));
    use TitlePlayVerb::{Play, Resume, Rewatch};
    assert_eq!(label(aim(Play, None, None, None), None), "titleMobile:play");
    assert_eq!(
        label(aim(Resume, Some("3:18"), None, None), None),
        "titleMobile:resumeAt time=3:18"
    );
    assert_eq!(
        label(aim(Resume, Some("3:18"), Some(1.0), Some(3.0)), Some(1.0)),
        "titleMobile:resumeEpisode season=1 episode=3"
    );
    assert_eq!(
        label(aim(Play, None, Some(2.0), Some(1.0)), Some(4.0)),
        "titleMobile:playSeason season=2 episode=1"
    );
    assert_eq!(
        label(aim(Play, None, None, Some(1.0)), Some(4.0)),
        "titleMobile:playEpisode season=1 episode=1"
    );
    assert_eq!(
        label(aim(Rewatch, None, Some(1.0), Some(1.0)), Some(4.0)),
        "titleMobile:rewatch"
    );
}

#[test]
fn the_scene_says_the_years_then_the_length_or_the_seasons() {
    let film = fiche(
        "Movie",
        json!({ "year": 2012.0, "runtimeMinutes": 125.0, "genres": ["SF", "Action", "Drame"] }),
    );
    assert_eq!(all(&headline(&film)), ["2012", "2 h 05", "SF, Action"]);
    let series = |more: Value| all(&headline(&fiche("Series", more)));
    assert_eq!(
        series(json!({ "year": 2008.0, "endYear": 2013.0, "seasonCount": 5.0, "runtimeMinutes": 45.0 })),
        [
            "titleMobile:yearsUntil from=2008 to=2013",
            "titleMobile:seasons count=5"
        ]
    );
    assert_eq!(
        series(json!({ "year": 2019.0, "status": "Continuing", "runtimeMinutes": 45.0 })),
        ["titleMobile:yearsSince from=2019"]
    );
    assert_eq!(
        series(json!({ "year": 2019.0, "endYear": 2019.0, "status": "Ended" })),
        ["2019"]
    );
    assert_eq!(
        all(&headline(&fiche(
            "Episode",
            json!({ "episodeCode": "S01E02", "runtimeMinutes": 60.0 })
        ))),
        ["S01E02", "1 h"]
    );
}

#[test]
fn a_fact_without_a_value_has_no_line() {
    assert!(facts(&fiche("Movie", json!({}))).is_empty());
    let film = fiche(
        "Movie",
        json!({ "originalTitle": "The A", "runtimeMinutes": 100.0, "criticRating": 87.5, "studios": ["1", "2", "3", "4", "5"],
            "resume": { "progress": 0.5, "remainingMinutes": 50.0 },
            "facts": { "released": "1927", "audio": ["Anglais"], "subtitles": [],
                "tech": { "video": "H264 1920×1080", "range": "HDR10", "subtitles": 0,
                    "audio": [{ "label": "AC3" }, { "label": "AC3" }, { "label": "DTS" }] } } }),
    );
    let lines = facts(&film);
    let words: Vec<String> = lines.iter().map(|line| said(&line.value)).collect();
    assert_eq!(
        words,
        [
            "The A",
            "1927",
            "1 h 40",
            "titleMobile:criticsValue score=88",
            "1, 2, 3, 4",
            "H264 1920×1080, HDR10",
            "Anglais"
        ]
    );
    assert_eq!(lines[2].left, Some(50.0), "l'heure de fin compte ce qui reste");
    assert_eq!(lines[6].note.as_deref(), Some("AC3 · DTS"));
    // Sans langue connue, le détail des pistes prend leur place ; une série n'a pas de durée à elle.
    let bare = fiche(
        "Series",
        json!({ "runtimeMinutes": 45.0,
        "facts": { "audio": [], "subtitles": [], "tech": { "video": null, "range": null, "subtitles": 0, "audio": [{ "label": "AC3" }] } } }),
    );
    let lines = facts(&bare);
    assert_eq!(
        (lines.len(), said(&lines[0].value).as_str(), &lines[0].note),
        (1, "AC3", &None)
    );
}
