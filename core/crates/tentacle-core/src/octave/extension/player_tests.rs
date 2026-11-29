//! Le LECTEUR face à une extension de musique, de bout en bout par la porte :
//! un titre hors bibliothèque se lit depuis la source que SON extension rend,
//! elle apprend ce qui va suivre et ce qui a été écouté au bout, et un titre
//! qui entre dans la bibliothèque bascule à chaud dans le moteur.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use super::tests::{ask, host_with_extension, sent};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const RESOLVE: &str = "/api/plugins/demo/music/resolve";

fn track(id: &str) -> Value {
    json!({ "key": format!("ext:demo:{id}"), "jellyfinId": null, "external": { "pluginId": "demo", "id": id },
        "title": id, "artists": [], "durationMs": 100_000, "availability": "remote" })
}

/// L'extension de doublure : `t1` se lit, `t2` est refusé, `t3` attend son budget une fois ;
/// le serveur rend la source d'un titre de la bibliothèque.
fn serve(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let waited = Cell::new(false);
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        if request.method == HttpMethod::Get && path.starts_with("/api/music/source/") {
            return Some(Ok(json_response(200, r#"{ "trackKey": "jf:abc", "url": "/bibliotheque/abc", "origin": "library", "format": { "codec": "flac" } }"#)));
        }
        if request.method != HttpMethod::Post || !path.starts_with("/api/plugins/demo/music/") {
            return None;
        }
        if path != RESOLVE {
            return Some(Ok(json_response(204, "")));
        }
        let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).ok()?;
        let answer = match body["ids"][0].as_str()? {
            "t1" => json!({ "sources": [{ "externalId": "t1", "source": { "trackKey": "ext:demo:t1", "url": "/flux/t1", "origin": "plugin" } }] }),
            "t2" => json!({ "sources": [], "refused": [{ "externalId": "t2", "reason": "region" }] }),
            _ if !waited.replace(true) => json!({ "sources": [], "retry": { "reason": "budget", "afterMs": 2_000 } }),
            id => json!({ "sources": [{ "externalId": id, "source": { "trackKey": format!("ext:demo:{id}"), "url": format!("/flux/{id}"), "origin": "plugin" } }] }),
        };
        Some(Ok(json_response(200, &answer.to_string())))
    });
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core()
        .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));
    events
}

/// Les ordres au moteur reçus depuis le dernier relevé : (ordre, clé du titre, adresse de la source).
fn commands(events: &Rc<RefCell<Vec<Value>>>) -> Vec<(String, String, String)> {
    let text = |value: &Value| value.as_str().unwrap_or("-").to_owned();
    events
        .borrow_mut()
        .drain(..)
        .filter(|event| event["type"] == "engine")
        .map(|event| {
            let command = &event["command"];
            let key = if command["trackKey"].is_string() {
                &command["trackKey"]
            } else {
                &command["track"]["key"]
            };
            (text(&command["command"]), text(key), text(&command["source"]["url"]))
        })
        .collect()
}

fn sound(host: &TestHost, key: &str, position_ms: u64) -> Value {
    let state = json!({ "status": "playing", "trackKey": key, "positionMs": position_ms });
    let told = ask(
        host,
        json!({ "event": { "type": "state", "state": state } }),
        "playerEngine",
    );
    host.settle();
    told
}

#[test]
fn an_extension_track_plays_from_the_source_its_extension_gives() {
    let host = host_with_extension();
    let events = serve(&host);
    ask(
        &host,
        json!({ "do": "playList", "tracks": [track("t1"), track("t2"), track("t3")], "index": 0 }),
        "player",
    );
    host.settle();
    assert_eq!(
        commands(&events),
        [("play".to_owned(), "ext:demo:t1".to_owned(), "/flux/t1".to_owned())]
    );
    // Un clic ne dit pas son intention ; le préchargement du suivant, si.
    assert_eq!(sent(&host, RESOLVE), [json!({ "ids": ["t1"] })]);

    // Le son arrive : l'extension apprend ce qui suit. Le suivant est REFUSÉ par sa source : grisé, et la
    // file en annonce un autre — qui attend son budget : rien n'est donné au moteur, sans erreur.
    sound(&host, "ext:demo:t1", 1_000);
    let asked = sent(&host, RESOLVE);
    assert_eq!(
        asked[1..],
        [
            json!({ "ids": ["t2"], "intent": "next" }),
            json!({ "ids": ["t3"], "intent": "next" })
        ]
    );
    let warned = sent(&host, "/api/plugins/demo/music/prefetch");
    assert_eq!(
        warned,
        [
            json!({ "ids": ["t2"], "intent": "next" }),
            json!({ "ids": ["t3"], "intent": "next" })
        ]
    );
    let queue = ask(&host, json!({}), "liveQueue");
    assert_eq!(
        queue["queue"]["items"][1]["track"]["playableReason"], "region",
        "{queue}"
    );
    assert_eq!(commands(&events), []);

    // Écouté presque au bout, puis « Suivant » : l'extension l'apprend ; le titre choisi attend son budget
    // (un clic précédent l'a déjà demandé : le lecteur réessaie de lui-même après le délai dit).
    sound(&host, "ext:demo:t1", 95_000);
    ask(&host, json!({ "do": "next" }), "player");
    host.advance(2_000);
    assert_eq!(
        sent(&host, "/api/plugins/demo/music/played"),
        [json!({ "externalId": "t1", "completed": true })]
    );
    assert_eq!(
        commands(&events),
        [("play".to_owned(), "ext:demo:t3".to_owned(), "/flux/t3".to_owned())]
    );
}

#[test]
fn a_track_that_enters_the_library_swaps_its_source_under_the_key_the_engine_knows() {
    let host = host_with_extension();
    let events = serve(&host);
    ask(
        &host,
        json!({ "do": "playList", "tracks": [track("t1")], "index": 0 }),
        "player",
    );
    host.settle();
    sound(&host, "ext:demo:t1", 1_000);
    commands(&events);
    let library = json!({ "key": "jf:abc", "jellyfinId": "abc", "external": null, "title": "t1", "artists": [], "durationMs": 100_000, "availability": "library" });
    let event = json!({ "type": "music:resolved", "pluginId": "demo", "externalId": "t1", "jellyfinId": "abc", "recording": null, "track": library });
    assert_eq!(ask(&host, json!({ "event": event }), "musicEvent")["handled"], true);
    host.settle();
    // Le moteur garde SA clé ; la source est désormais celle de la bibliothèque, à la même position.
    assert_eq!(
        commands(&events),
        [(
            "swapSource".to_owned(),
            "ext:demo:t1".to_owned(),
            "/bibliotheque/abc".to_owned()
        )]
    );
    let state = ask(&host, json!({}), "playerState");
    assert_eq!(state["snapshot"]["current"]["key"], "jf:abc");
    assert_eq!(
        (
            state["snapshot"]["origin"].as_str(),
            state["snapshot"]["format"]["codec"].as_str()
        ),
        (Some("library"), Some("flac"))
    );
    // Un état que le moteur dit sous son ancienne clé reste celui du titre en cours.
    assert_eq!(sound(&host, "ext:demo:t1", 2_000)["position"]["positionMs"], 2_000.0);
}
