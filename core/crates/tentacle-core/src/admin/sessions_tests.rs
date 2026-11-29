//! La parité des sessions en direct avec le TypeScript (`sessions.parity.test.ts`).

use serde_json::{Value, json};

use super::sessions::{delivery_of, listening_line, now_playing_title, session_offers_message};
use crate::parity;

#[test]
fn sessions_match_typescript() {
    for case in parity::load::<Value, Value>("admin/sessions.cases.json") {
        let i = &case.input;
        let rendered = if i["kind"] == "delivery" {
            Value::from(delivery_of(&i["session"], i["states"].as_bool().unwrap()))
        } else {
            let item = i.get("item").filter(|item| !item.is_null());
            json!({
                "title": item.map(now_playing_title),
                "listening": item.and_then(listening_line),
                "offersMessage": session_offers_message(item),
            })
        };
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
}

#[test]
fn the_page_dresses_each_session() {
    let raw = json!({ "sessions": [
        { "userName": "a", "playMethod": "Transcode", "transcoding": null, "nowPlaying": { "name": "Dune", "type": "Movie" } },
        { "userName": "b", "nowPlaying": null }
    ], "groups": [] });
    let view = super::sessions::decorate(&raw, true);
    assert_eq!(view.sessions[0].delivery, Some("pending"));
    assert_eq!(view.sessions[1].delivery, None);
    assert!(view.sessions[1].offers_message);
}
