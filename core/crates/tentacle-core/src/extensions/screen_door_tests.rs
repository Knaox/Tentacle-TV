//! Les règles des écrans des extensions, éprouvées PAR LA PORTE.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn data(intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = TestHost::new().ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("extensions"), &kind));
    reply["data"].clone()
}

#[test]
fn a_list_of_extensions_gets_its_proper_names() {
    let items = json!([
        { "pluginId": "guet", "installedName": "Demander — catalogue", "catalogName": "Guet — catalogue (unofficial)" },
        { "pluginId": "guet", "installedName": "Guet — catalogue" },
        { "pluginId": "sans-nom" },
    ]);
    assert_eq!(
        data(json!({ "domain": "extensions", "type": "extensionNames", "items": items })),
        json!(["Guet", "Guet", "sans-nom"])
    );
}

#[test]
fn a_field_value_becomes_the_text_of_the_state() {
    assert_eq!(
        data(json!({ "domain": "extensions", "type": "viewStateTexts",
            "values": [true, false, null, 12, "texte", ["a", "b"], [1, 2]] })),
        json!(["1", "", "", "12", "texte", "a,b", "1,2"])
    );
}

#[test]
fn the_seasons_sheet_checks_only_what_the_library_misses() {
    let season =
        |number: i64| json!({ "number": number, "name": null, "episodeCount": 8, "badge": null, "requestable": true });
    let answer = json!({ "seasons": [season(1), season(2), season(3)], "failure": null });
    let sheet = data(json!({ "domain": "extensions", "type": "seasonPick", "answer": answer,
        "checked": [1, 2], "library": [1] }));
    assert_eq!((&sheet["requestable"], &sheet["chosen"]), (&json!([2, 3]), &json!([2])));
    assert_eq!(sheet["rows"].as_array().map(Vec::len), Some(3));
    let reading = data(json!({ "domain": "extensions", "type": "seasonPick" }));
    assert_eq!(
        (&reading["rows"], &reading["message"]),
        (&Value::Null, &json!("loading"))
    );
}
