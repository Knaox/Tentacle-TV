//! Un seul canal pour l'appareil : ce qu'il devient quand l'app passe derrière, et quand elle revient.

use serde_json::{Value, json};

use super::channel_use;
use crate::connectivity::cadence::set_music;
use crate::host::testing::TestHost;

fn live(host: &TestHost, front: bool) {
    let kind = if front { "liveStart" } else { "liveStop" };
    host.ask(json!({ "domain": "library", "type": kind }));
    host.settle();
}

/// L'app devant, sur un serveur qui accepte le jeton.
fn app() -> TestHost {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        match message["type"].as_str() {
            Some("auth") => vec![json!({ "type": "auth_ok" }).to_string()],
            Some("ping") => vec![json!({ "type": "pong", "t": message["t"], "serverTime": 7 }).to_string()],
            _ => Vec::new(),
        }
    });
    live(&host, true);
    host
}

/// Le canal est-il ouvert ? La dernière socket, si personne ne l'a refermée.
fn open(host: &TestHost) -> bool {
    host.sockets.last().is_some_and(|socket| socket.closed().is_none())
}

fn opened(host: &TestHost) -> usize {
    host.sockets.attempts().len()
}

#[test]
fn at_rest_the_channel_follows_the_app() {
    let host = app();
    assert!(open(&host));
    live(&host, false);
    assert!(!open(&host), "personne ne regarde");
    host.advance(600_000);
    assert_eq!(opened(&host), 1, "rien ne se rouvre derrière");
    live(&host, true);
    assert!(open(&host));
    assert_eq!(opened(&host), 2);
}

/// La musique continue, l'écran verrouillé : son canal aussi, et il ne lui survit pas.
#[test]
fn music_keeps_it_behind_and_no_longer() {
    let host = app();
    set_music(&host.context(), true);
    live(&host, false);
    host.advance(600_000);
    assert!(open(&host) && opened(&host) == 1, "la même connexion");
    set_music(&host.context(), false);
    host.advance(60_000);
    assert!(!open(&host), "la pause le ferme dans la minute");
    host.advance(600_000);
    assert_eq!(opened(&host), 1);
    set_music(&host.context(), true);
    host.settle();
    assert!(open(&host), "« Lecture » sur l'écran verrouillé");
    live(&host, true);
    assert_eq!(opened(&host), 2, "vive, elle reste");
}

/// Le système endort une app derrière : ses battements s'arrêtent, et le serveur a fermé sans qu'elle l'entende.
#[test]
fn a_phone_that_slept_opens_again_as_soon_as_it_is_back() {
    let host = app();
    set_music(&host.context(), true);
    live(&host, false);
    host.sockets.serve(|text| {
        let greets = text.contains("\"auth\"");
        greets.then(|| r#"{"type":"auth_ok"}"#.to_owned()).into_iter().collect()
    });
    host.time.jump_to(host.time.elapsed_ms() + 600_000);
    live(&host, true);
    assert_eq!(opened(&host), 2, "sans attendre un battement perdu");
    assert!(open(&host));
}

#[test]
fn a_server_that_is_back_is_not_waited_for() {
    let host = app();
    host.sockets.last().unwrap().drops();
    host.settle();
    channel_use::server_is_back(&host.context());
    host.settle();
    assert_eq!(opened(&host), 2);
    channel_use::server_is_back(&host.context());
    host.settle();
    assert_eq!(opened(&host), 2, "ouvert, il reste");
}
