//! Les widgets, d'une vraie écoute : ce qu'ils apprennent, quand, et ce qu'un autre compte y laisse. Rien.

use serde_json::{Value, json};

use super::last::LAST_LISTENING_KEY;
use crate::octave::player::rig::{Rig, id, track};
use crate::session::{Session, install};

fn key(n: usize) -> String {
    format!("jf:{}", id(n))
}

/// Un téléphone ; une playlist de trois titres vient d'être lancée, le premier joue à 30 s.
fn playing() -> Rig {
    let rig = Rig::new(3);
    rig.engine(json!({ "type": "attach", "absoluteSources": true, "scope": "app" }));
    rig.act(
        json!({ "do": "playList", "tracks": [track(0), track(1), track(2)], "index": 0, "contextId": "playlist:p1" }),
    );
    rig.engine_state("playing", &key(0), 30_000);
    rig
}

/// Ce que les widgets ont appris depuis le dernier relevé.
fn told(rig: &Rig) -> Vec<Value> {
    let events: Vec<Value> = rig.events.borrow_mut().drain(..).collect();
    events
        .into_iter()
        .filter(|event| event["type"] == "widget")
        .map(|event| event["news"].clone())
        .collect()
}

fn kept(rig: &Rig) -> Value {
    let text = rig.host.platform.item(LAST_LISTENING_KEY);
    text.map_or(Value::Null, |text| {
        serde_json::from_str(&text).expect("un carnet lisible")
    })
}

#[test]
fn the_title_shows_once_it_settles_and_a_pause_at_once() {
    let rig = playing();
    assert_eq!(told(&rig), Vec::<Value>::new(), "pas encore posé");
    rig.host.advance(400);
    let shown = told(&rig);
    assert_eq!(shown.len(), 1, "{shown:?}");
    let now = &shown[0]["now"];
    assert_eq!(
        (
            &shown[0]["say"],
            &now["key"],
            &now["title"],
            &now["playing"],
            &now["hasNext"]
        ),
        (
            &json!("now"),
            &json!(key(0)),
            &json!("Titre 0"),
            &json!(true),
            &json!(true)
        )
    );
    // Il reste deux minutes et demie, et cinq de marge.
    assert_eq!(now["heldMs"], 450_000.0);
    // Au fil de la position, rien.
    rig.engine_state("playing", &key(0), 31_000);
    rig.host.advance(1_000);
    assert_eq!(told(&rig), Vec::<Value>::new());
    rig.act(json!({ "do": "pause" }));
    let paused = told(&rig);
    assert_eq!(
        (&paused[0]["now"]["playing"], &paused[0]["now"]["heldMs"]),
        (&json!(false), &json!(600_000.0))
    );
    rig.act(json!({ "do": "clear" }));
    assert_eq!(told(&rig), [json!({ "say": "stopped" })]);
}

#[test]
fn the_desktop_has_no_widget() {
    let rig = Rig::new(3);
    rig.act(json!({ "do": "playList", "tracks": [track(0)], "index": 0, "contextId": "playlist:p1" }));
    rig.engine_state("playing", &key(0), 30_000);
    rig.host.advance(1_000);
    assert_eq!((told(&rig), kept(&rig)), (Vec::new(), Value::Null));
}

#[test]
fn the_last_listening_is_noted_and_comes_back_after_quitting() {
    let rig = playing();
    rig.host.advance(400);
    let book = kept(&rig);
    assert_eq!(
        (
            &book["recent"],
            &book["playback"]["contextId"],
            &book["playback"]["cursor"]
        ),
        (&json!(["p1"]), &json!("playlist:p1"), &json!(0))
    );
    // Le titre suivant, enchaîné par le son.
    rig.engine(json!({ "type": "advanced", "fromKey": key(0), "toKey": key(1) }));
    rig.host.advance(400);
    assert_eq!(kept(&rig)["playback"]["cursor"], 1);
    // « Arrêter la musique » : plus rien en cours, et « Reprendre » retrouve ce titre-là.
    rig.act(json!({ "do": "clear" }));
    rig.commands();
    let resumed = rig.host.ask(json!({ "domain": "octave", "type": "resumeLast" }));
    rig.host.settle();
    assert_eq!(resumed["data"], true);
    assert_eq!(rig.commands().first().map(String::as_str), Some("play Titre 1"));
    // En pause, elle repart ; en marche, rien ne bouge.
    rig.engine_state("playing", &key(1), 5_000);
    rig.act(json!({ "do": "pause" }));
    rig.commands();
    for wanted in [&["resume"][..], &[]] {
        assert_eq!(
            rig.host.ask(json!({ "domain": "octave", "type": "resumeLast" }))["data"],
            true
        );
        rig.host.settle();
        assert_eq!(rig.commands(), wanted);
    }
}

#[test]
fn another_account_erases_everything_even_if_the_music_was_never_opened() {
    let rig = Rig::new(1);
    let mine = Session::clone(&rig.host.context().session.current().expect("une séance"));
    let view = mine.view();
    let owner = format!("{}|{}", view.server_url, view.user_id);
    let book = json!({ "owner": owner, "playback": null, "recent": ["p1"] });
    rig.host.platform.set_item(LAST_LISTENING_KEY, &book.to_string());
    // Le même compte, un jeton neuf : rien ne bouge.
    install(&rig.host.context(), Some(Session::clone(&mine)));
    rig.host.settle();
    assert_eq!((kept(&rig), told(&rig)), (book, Vec::new()));
    install(&rig.host.context(), None);
    rig.host.settle();
    assert_eq!((kept(&rig), told(&rig)), (Value::Null, vec![json!({ "say": "clear" })]));
    assert_eq!(
        rig.host.ask(json!({ "domain": "octave", "type": "resumeLast" }))["data"],
        false
    );
}
