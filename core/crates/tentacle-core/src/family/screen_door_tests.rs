//! Les règles des écrans de la Famille, éprouvées PAR LA PORTE.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn ask(kind: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "family", "type": kind });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    let reply = TestHost::new().ask(intent);
    assert_eq!(reply["status"], "ok", "{kind} : {reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("family"), &json!(kind)));
    reply["data"].clone()
}

fn ratings() -> Value {
    json!([{ "name": "PG-13", "score": 12, "subScore": null }, { "name": "12", "score": 12, "subScore": null },
        { "name": "G", "score": 0, "subScore": null }])
}

fn weekday(from: f64, to: f64) -> Value {
    json!({ "dayOfWeek": "Weekday", "startHour": from, "endHour": to })
}

#[test]
fn the_scale_groups_the_ratings_and_names_the_one_in_place() {
    let scale = ask(
        "parentalScale",
        json!({ "ratings": ratings(), "score": 12, "labelMax": 1 }),
    );
    let labels: Vec<&Value> = scale["choices"]
        .as_array()
        .expect("une échelle")
        .iter()
        .map(|c| &c["label"])
        .collect();
    assert_eq!(labels, [&json!("G"), &json!("PG-13 +1")]);
    assert_eq!(
        (&scale["current"]["key"], &scale["current"]["label"]),
        (&json!("12"), &json!("PG-13 +1"))
    );
    assert_eq!(
        ask("parentalScale", json!({ "ratings": ratings() }))["current"],
        Value::Null
    );
}

#[test]
fn a_draft_adds_and_removes_without_doubles() {
    let shown = ask(
        "parentalUnratedTypes",
        json!({ "offered": ["Movie", "Book"], "value": ["Autre"] }),
    );
    assert_eq!(shown, json!(["Book", "Movie", "Autre"]));
    let toggled = ask(
        "parentalListToggle",
        json!({ "list": ["a", "b"], "id": "a", "on": true }),
    );
    assert_eq!(toggled, json!(["b", "a"]));
    let tags = |gesture: Value| {
        ask(
            "parentalTags",
            json!({ "list": ["Horreur"], "gesture": gesture, "known": ["Horreur", "Guerre", "Gore"],
            "query": " g ", "max": 1 }),
        )
    };
    let added = tags(json!({ "kind": "add", "tag": "  mots   crus " }));
    assert_eq!(added["list"], json!(["Horreur", "mots crus"]));
    assert_eq!(
        (&added["typed"], &added["suggestions"]),
        (&json!("g"), &json!(["Guerre"]))
    );
    assert_eq!(
        tags(json!({ "kind": "add", "tag": "HORREUR" }))["list"],
        json!(["Horreur"])
    );
    assert_eq!(tags(json!({ "kind": "remove", "tag": "Horreur" }))["list"], json!([]));
}

#[test]
fn the_schedules_are_checked_and_written() {
    let added = ask(
        "parentalSchedules",
        json!({ "list": [], "draft": weekday(7.5, 24.0),
        "gesture": { "kind": "add", "schedule": weekday(7.5, 24.0) } }),
    );
    assert_eq!(
        (&added["rows"][0]["from"], &added["rows"][0]["to"]),
        (&json!("7:30"), &json!("0:00"))
    );
    assert_eq!(
        (&added["draftValid"], &added["draftKnown"]),
        (&json!(true), &json!(true))
    );
    let refused = ask(
        "parentalSchedules",
        json!({ "list": [], "draft": weekday(9.0, 8.0),
        "gesture": { "kind": "add", "schedule": weekday(9.0, 8.0) } }),
    );
    assert_eq!((&refused["rows"], &refused["draftValid"]), (&json!([]), &json!(false)));
    let never = json!([{ "dayOfWeek": "Sunday", "startHour": 24, "endHour": 24 }]);
    assert_eq!(ask("parentalSchedules", json!({ "list": never }))["never"], json!(true));
    let removed = ask(
        "parentalSchedules",
        json!({ "list": never, "gesture": { "kind": "remove", "index": 0 } }),
    );
    assert_eq!(removed["rows"], json!([]));
    let choices = ask("parentalScheduleChoices", json!({}));
    assert_eq!(choices["days"].as_array().map(Vec::len), Some(10));
    assert_eq!(choices["hours"][15], json!({ "hour": 7.5, "label": "7:30" }));
}

#[test]
fn the_summary_says_what_will_be_in_force() {
    let none = ask("parentalNone", json!({}));
    let ceiling = json!({ "maxParentalRating": 12, "maxParentalSubRating": null, "blockUnratedItems": [],
        "blockedTags": [], "accessSchedules": [], "allowedTags": [] });
    let summary = ask(
        "parentalSummary",
        json!({ "ceiling": ceiling, "wanted": none, "ratings": ratings() }),
    );
    assert_eq!(summary["set"], json!(false), "le brouillon ne pose rien, le plafond si");
    assert_eq!(
        summary["parts"],
        json!([{ "key": "summary.ratingMax", "values": { "rating": "PG-13/12" } }])
    );
}

#[test]
fn a_composed_family_says_what_stops_it() {
    let problem = |owner: Value, members: Value| {
        ask(
            "composeProblem",
            json!({ "owner": owner, "members": members, "maxProfiles": 2 }),
        )
    };
    assert_eq!(problem(Value::Null, json!([])), json!("empty"));
    assert_eq!(problem(Value::Null, json!([{ "userId": "b" }])), json!("pickOwner"));
    assert_eq!(problem(json!("a"), json!([{ "userId": "A" }])), json!("duplicate"));
    assert_eq!(
        problem(json!("a"), json!([{ "userId": "b" }, { "userId": "c" }])),
        json!("tooMany")
    );
    assert_eq!(problem(json!("a"), json!([{ "userId": "b" }])), Value::Null);
}

#[test]
fn each_profile_color_has_its_two_stops() {
    let stops = ask("profileColors", json!({ "colors": ["violet", "inconnue"] }));
    let expected = ["violet", "inconnue"].map(crate::family::client::profile_color_stops);
    assert_eq!(stops, json!(expected));
}

#[test]
fn the_opening_asks_who_is_watching_within_its_delay() {
    assert_eq!(
        ask("familyDelays", json!({})),
        json!({ "candidatesSearchMs": 300, "launchCheckMs": 1500, "pinSettleMs": 1500 })
    );
    let opening =
        |origin: &str, server: bool| ask("openingQuestion", json!({ "origin": origin, "withServer": server }));
    assert_eq!(opening("restored", true), json!("mirrorFirst"));
    assert_eq!(
        (opening("signedIn", true), opening("signedIn", false)),
        (json!("serverOnly"), json!("none"))
    );
    let late = |elapsed: i64| {
        ask(
            "lateAnswerAsks",
            json!({ "freshAsks": true, "elapsedMs": elapsed, "settled": false }),
        )
    };
    assert_eq!((late(1500), late(1501)), (json!(true), json!(false)));
}

#[test]
fn the_pin_is_proposed_once_the_app_is_calm() {
    let scene = |covered: bool| {
        json!({ "scene": { "signedIn": true, "settled": false, "offline": false, "entryScreen": false,
            "covered": covered } })
    };
    assert_eq!(ask("pinStartupStep", scene(false)), json!("read"));
    assert_eq!(ask("pinStartupStep", scene(true)), json!("wait"));
    assert_eq!(
        ask(
            "pinStartupProposes",
            json!({ "read": { "card": true, "startup": true } })
        ),
        json!(true)
    );
    assert_eq!(ask("pinStartupProposes", json!({})), json!(false));
    assert_eq!(
        ask("pinStartupEffect", json!({ "choice": "never" })),
        json!({ "openPinEditor": false, "dismissForAccount": true })
    );
}
