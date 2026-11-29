//! La pilule de lecture d'une série sur la fiche (`DetailPlayButton`) : « Reprendre S2 · E3 »
//! d'un épisode commencé, « Lecture S2 · E1 » du suivant, « Lecture » tout court au début.

use serde_json::json;

use super::watch_state::{NextEpisodeResult, SeriesPlayPill, series_play_pill};

fn result(value: serde_json::Value) -> NextEpisodeResult {
    serde_json::from_value(value).expect("un état de série")
}

fn episode(season: i32, number: i32) -> serde_json::Value {
    json!({ "Id": format!("e{season}{number}"), "Name": "Épisode", "Type": "Episode",
            "ParentIndexNumber": season, "IndexNumber": number })
}

#[test]
fn la_pilule_dit_le_verbe_et_l_episode_vise() {
    let next = result(json!({ "type": "next", "episode": episode(2, 1) }));
    assert_eq!(
        series_play_pill(&next),
        SeriesPlayPill {
            resume: false,
            code: Some("S2 · E1".into())
        }
    );
    let going = result(json!({ "type": "continue", "episode": episode(2, 3), "positionTicks": 600_000_000 }));
    assert_eq!(
        series_play_pill(&going),
        SeriesPlayPill {
            resume: true,
            code: Some("S2 · E3".into())
        }
    );
    let start = result(json!({ "type": "start", "episode": episode(1, 1) }));
    assert_eq!(series_play_pill(&start), SeriesPlayPill::default());
    let done = result(json!({ "type": "completed" }));
    assert_eq!(series_play_pill(&done), SeriesPlayPill::default());
}
