//! La page des statistiques, éprouvée PAR LA PORTE.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn data(intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = TestHost::new().ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("community"), &kind));
    reply["data"].clone()
}

#[test]
fn shares_and_times_are_written_in_the_language() {
    let texts = |lang: &str| {
        data(json!({ "domain": "community", "type": "statsTexts", "lang": lang,
            "shares": [0.324, 0.001], "seconds": [12_000, 45] }))
    };
    assert_eq!(
        texts("fr-FR"),
        json!({ "percents": ["32\u{202f}%", "< 1\u{202f}%"], "watchTimes": ["3 h 20", "< 1 min"] })
    );
    assert_eq!(
        texts("en"),
        json!({ "percents": ["32%", "< 1%"], "watchTimes": ["3 h 20 min", "< 1 min"] })
    );
}

#[test]
fn a_grid_says_its_rhythm_its_levels_and_its_axis() {
    // Tout le temps regardé tient le mardi à 21 h.
    let mut grid = vec![0.0; 168];
    grid[24 + 21] = 3600.0;
    let rhythm = data(json!({ "domain": "community", "type": "statsRhythm", "grid": grid }));
    assert_eq!((&rhythm["topWeekday"], &rhythm["topHour"]), (&json!(1), &json!(21)));
    assert_eq!(rhythm["topDaypart"], "evening");
    assert_eq!(
        data(json!({ "domain": "community", "type": "statsHeat", "values": [0, 1, 8], "max": 8 })),
        json!([0.0, 1.0, 4.0])
    );
    assert_eq!(
        data(json!({ "domain": "community", "type": "statsAxis", "maxValue": 7, "targetTicks": 4 })),
        json!({ "max": 8.0, "step": 2.0, "ticks": [0.0, 2.0, 4.0, 6.0, 8.0] })
    );
}
