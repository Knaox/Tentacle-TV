//! Ce qu'une app reçoit d'une vue RANGÉE, et ce qui ne change pas pour celle qui ne le demande pas.

use serde_json::{Value, json};

use super::arrange_document;
use crate::extensions::views::{ViewSource, read_view_document};

fn read(body: &Value) -> crate::extensions::views::ViewDocument {
    let source = ViewSource {
        plugin_id: "demo".to_owned(),
        image_hosts: Vec::new(),
    };
    let raw = json!({ "contract": 1, "title": "Démo", "body": body });
    read_view_document(Some(&raw), &source).expect("une vue")
}

fn arranged(body: &Value) -> Value {
    let mut view = read(body);
    arrange_document(&mut view, "fr");
    serde_json::to_value(&view).expect("du JSON")["body"].clone()
}

fn calendar(mode: &str, value: &str, today: &str, dates: &[&str]) -> Value {
    let events: Vec<Value> = dates
        .iter()
        .enumerate()
        .map(|(at, date)| json!({ "id": format!("e{at}"), "date": date, "title": "Sortie" }))
        .collect();
    json!([{ "kind": "calendar", "mode": mode, "param": "at", "value": value, "title": "P", "today": today, "events": events }])
}

#[test]
fn a_list_says_whether_it_is_a_wall_and_a_poster_how_much_color_it_has() {
    let body = json!([{ "kind": "section", "title": "S", "children": [
        { "kind": "list", "thumb": "poster", "items": [
            { "id": "a", "title": "A", "progress": { "value": 0.4 } }, { "id": "b", "title": "B" }] },
        { "kind": "list", "items": [{ "id": "c", "title": "C" }] }] }]);
    let nodes = arranged(&body)[0]["children"].clone();
    assert_eq!((&nodes[0]["look"], &nodes[1]["look"]), (&json!("wall"), &json!("rows")));
    assert_eq!(nodes[0]["items"][0]["reveal"], 0.4);
    assert_eq!(nodes[0]["items"][1]["reveal"], 0.0);
    assert!(nodes[1]["items"][0].get("reveal").is_none());
}

#[test]
fn a_filter_says_if_it_is_set() {
    let sort = |value: &str| {
        json!([{ "kind": "filters", "look": "chips", "sections": [{ "title": "Trier", "fields": [
        { "key": "sort", "kind": "select", "label": "Trier", "value": value,
          "options": [{ "value": "new", "label": "Récents" }, { "value": "old", "label": "Anciens" }] }] }] }])
    };
    assert_eq!(arranged(&sort("new"))[0]["sections"][0]["posed"], false);
    assert_eq!(arranged(&sort("old"))[0]["sections"][0]["posed"], true);
}

#[test]
fn a_month_is_whole_weeks_and_knows_what_falls_each_day() {
    let days = arranged(&calendar(
        "month",
        "2026-12",
        "2026-12-24",
        &["2026-12-24", "2026-12-24", "2026-12-31"],
    ))[0]["days"]
        .clone();
    assert_eq!(days.as_array().map(Vec::len), Some(35));
    assert_eq!(
        (&days[0]["date"], &days[0]["inside"]),
        (&json!("2026-11-30"), &json!(false))
    );
    let today = &days[24];
    assert_eq!((&today["when"], &today["events"]), (&json!("today"), &json!([0, 1])));
    assert_eq!(
        (&today["number"], &today["weekday"], &today["name"]),
        (&json!(24), &json!("jeu."), &json!("Jeudi"))
    );
    assert_eq!(
        (&days[31]["when"], &days[31]["events"]),
        (&json!("coming"), &json!([2]))
    );
}

#[test]
fn a_week_has_seven_days_and_a_thread_only_its_own_with_today() {
    let week = arranged(&calendar("week", "2026-12-21", "2026-12-24", &["2026-12-25"]))[0]["days"].clone();
    assert_eq!(week.as_array().map(Vec::len), Some(7));
    assert_eq!((&week[4]["events"], &week[0]["when"]), (&json!([0]), &json!("past")));
    let thread = arranged(&calendar(
        "agenda",
        "2026-12",
        "2026-12-24",
        &["2026-12-22", "2026-12-26"],
    ));
    let dates: Vec<&Value> = thread[0]["days"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|day| &day["date"])
        .collect();
    assert_eq!(dates, ["2026-12-22", "2026-12-24", "2026-12-26"]);
    // Une période que l'app ne sait pas situer : la semaine de sa première sortie ; sans sortie, rien.
    assert_eq!(
        arranged(&calendar("week", "bientot", "2026-12-24", &["2026-12-25"]))[0]["days"][0]["date"],
        "2026-12-21"
    );
    assert_eq!(
        arranged(&calendar("agenda", "bientot", "2026-12-24", &[]))[0]["days"],
        json!([])
    );
}

#[test]
fn a_view_nobody_arranges_is_the_one_the_extension_served() {
    let body = json!([{ "kind": "list", "items": [{ "id": "c", "title": "C" }] },
        { "kind": "filters", "sections": [{ "fields": [{ "key": "q", "kind": "search", "label": "Chercher" }] }] },
        calendar("week", "2026-12-21", "2026-12-24", &["2026-12-25"])[0]]);
    let plain = serde_json::to_value(read(&body)).expect("du JSON")["body"].clone();
    assert!(plain[0].get("look").is_none());
    assert!(plain[1]["sections"][0].get("posed").is_none());
    assert!(plain[2].get("days").is_none());
}
