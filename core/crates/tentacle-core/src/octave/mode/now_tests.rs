//! Octave est-il là : ce que dit le serveur, une panne, un compte sans musique, et la photographie du prochain lancement.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::rows::tests::declares;

const MIRROR: &str = "tentacle_octave_launch";

fn now(host: &TestHost, entered: bool) -> Value {
    let told = host.ask(json!({ "domain": "octave", "type": "modeNow", "entered": entered }));
    assert_eq!(told["status"], "ok", "{told}");
    host.settle();
    host.ask(json!({ "domain": "octave", "type": "modeNow" }))["data"].clone()
}

fn status(host: &TestHost, body: Value) {
    host.http
        .json(HttpMethod::Get, "/api/music/status", 200, &body.to_string());
}

fn owner(host: &TestHost) -> String {
    let view = host.context().session.current().unwrap().view();
    format!("{}|{}", view.server_url, view.user_id)
}

#[test]
fn a_server_with_music_opens_octave_and_the_next_launch_knows_it() {
    let host = TestHost::with_server_session();
    declares(&host, &["music.library"]);
    status(&host, json!({ "available": true }));
    assert_eq!(
        now(&host, false),
        json!({ "verdict": "open", "switchShown": true, "available": true })
    );
    assert_eq!(host.platform.item(MIRROR), None, "personne n'est entré dans Octave");
    now(&host, true);
    let kept: Value = serde_json::from_str(&host.platform.item(MIRROR).unwrap()).unwrap();
    assert_eq!(kept, json!({ "owner": owner(&host), "available": true }));
}

#[test]
fn an_absence_the_server_told_gives_the_films_back() {
    for body in [
        json!({ "available": false }),
        json!({ "available": true, "octaveAccess": false }),
    ] {
        let host = TestHost::with_server_session();
        declares(&host, &["music.library"]);
        status(&host, body);
        assert_eq!(
            now(&host, true),
            json!({ "verdict": "leave", "switchShown": false, "available": false })
        );
        assert!(host.platform.item(MIRROR).unwrap().contains("false"));
    }
    let old = TestHost::with_server_session();
    declares(&old, &[]);
    assert_eq!(now(&old, true)["verdict"], "leave", "un serveur sans musique");
}

#[test]
fn a_failure_is_never_an_absence() {
    let host = TestHost::with_server_session();
    declares(&host, &["music.library"]);
    host.http.json(HttpMethod::Get, "/api/music/status", 500, "{}");
    let view = now(&host, true);
    assert_eq!(view["verdict"], "open");
    assert_eq!(
        host.platform.item(MIRROR),
        None,
        "une panne n'entre pas dans la photographie"
    );
}

#[test]
fn the_picture_of_the_last_launch_opens_before_the_server_answers() {
    let host = TestHost::with_server_session();
    let mirror = json!({ "owner": owner(&host), "available": true });
    host.platform.set_item(MIRROR, &mirror.to_string());
    let config = json!({ "version": "1.61.0", "capabilities": ["music.library"] });
    host.http.json(HttpMethod::Get, "/api/config", 200, &config.to_string());
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    status(&host, json!({ "available": true }));
    let first = host.ask(json!({ "domain": "octave", "type": "modeNow" }))["data"].clone();
    assert_eq!(
        first,
        json!({ "verdict": "open", "switchShown": true, "available": true }),
        "ni trou, ni attente"
    );
}

#[test]
fn a_right_taken_back_is_told_without_being_asked() {
    let host = TestHost::with_server_session();
    declares(&host, &["music.library"]);
    let allowed = Rc::new(Cell::new(true));
    let says = allowed.clone();
    host.http.handle(move |request| {
        let body = json!({ "available": true, "octaveAccess": says.get() });
        (path_and_query(&request.url) == "/api/music/status").then(|| Ok(json_response(200, &body.to_string())))
    });
    assert_eq!(now(&host, true)["verdict"], "open");
    let heard = Rc::new(Cell::new(0));
    let count = heard.clone();
    host.context().events.subscribe(move |event| {
        count.set(count.get() + usize::from(event.contains("modeChanged")));
    });
    allowed.set(false);
    let rights = crate::door::Event::Freshness(crate::freshness::FreshnessEvent::Rights);
    host.context().events.emit(&rights);
    host.settle();
    assert_eq!(heard.get(), 1);
    assert_eq!(now(&host, true)["verdict"], "leave");
}
