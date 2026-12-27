//! Les règles de « Pour vous », éprouvées PAR LA PORTE.

use serde_json::{Value, json};

use super::reco_view::{RecoPageView, reco_page_view};
use crate::host::testing::TestHost;
use crate::session::Provider;

fn data(intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = TestHost::new().ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("discovery"), &kind));
    reply["data"].clone()
}

fn page(titles: &[&str]) -> RecoPageView {
    let items: Vec<Value> = titles
        .iter()
        .map(|title| json!({ "key": title, "title": title, "jellyfinItemId": title }))
        .collect();
    let page = json!({ "state": "ready", "rows": [{ "key": "forYou", "items": items }] });
    reco_page_view(Provider::Tentacle, &page, |id: &str| format!("jf:{id}"))
}

#[test]
fn a_served_page_waits_and_says_whether_it_brings_something_new() {
    let served = |shown: Value, served: RecoPageView| {
        data(json!({ "domain": "discovery", "type": "recoServedPage", "shown": shown, "served": served }))
    };
    let shown = json!(page(&["a", "b"]));
    assert_eq!(
        served(shown.clone(), page(&["a", "c"])),
        json!({ "verdict": "hold", "hasNew": true })
    );
    // Réordonner n'invite à rien.
    let again = served(shown.clone(), page(&["b", "a"]));
    assert_eq!((&again["verdict"], &again["hasNew"]), (&json!("hold"), &json!(false)));
    // Un titre écarté s'en va tout de suite ; les autres ne bougent pas.
    let fewer = served(shown.clone(), page(&["b"]));
    assert_eq!(fewer["page"]["rows"][0]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(served(shown, page(&["a", "b"]))["verdict"], "keep");
    assert_eq!(
        served(Value::Null, page(&["a"])),
        json!({ "verdict": "adopt", "hasNew": false })
    );
}

#[test]
fn translated_phrases_are_elided_in_french_only() {
    let texts = json!(["Du réalisateur de Iron Man", "Parce que vous avez aimé"]);
    let phrases =
        |locale: &str| data(json!({ "domain": "discovery", "type": "recoPhrases", "texts": texts, "locale": locale }));
    assert_eq!(
        phrases("fr-FR"),
        json!(["Du réalisateur d'Iron Man", "Parce que vous avez aimé"])
    );
    assert_eq!(phrases("en"), texts);
    assert_eq!(
        data(json!({ "domain": "discovery", "type": "coldStartTarget" })),
        json!(5)
    );
}
