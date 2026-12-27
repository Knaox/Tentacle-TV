//! Ce que la sonde d'un téléphone ne fait pas, et ce qui la réveille : le compte des `/api/health` est la preuve.

use serde_json::json;

use super::tests::{Health, ask, bench};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const PACE_MS: u64 = 90_000;

fn probes(host: &TestHost) -> usize {
    host.http.count(HttpMethod::Get, "/api/health")
}

fn jellyfin_probes(host: &TestHost) -> usize {
    let asked = |url: &&String| url.ends_with("/api/jellyfin/System/Info/Public");
    host.http.urls().iter().filter(asked).count()
}

fn app_active(host: &TestHost, active: bool) {
    host.ask(json!({ "domain": "session", "type": "appActive", "active": active }));
}

fn quiet(host: &TestHost, kept_video: bool) {
    ask(host, "quiet", json!({ "playing": { "keptVideo": kept_video } }));
}

/// Octave sur un téléphone : un titre joue, ou se met en pause.
fn music(host: &TestHost, playing: bool) {
    let octave = |mut intent: serde_json::Value| {
        intent["domain"] = json!("octave");
        host.ask(intent);
        host.settle();
    };
    if !playing {
        return octave(json!({ "type": "player", "do": "pause" }));
    }
    octave(json!({ "type": "playerNews", "event": { "type": "attach", "scope": "app" } }));
    let track =
        json!({ "key": "jf:a", "jellyfinId": "a", "title": "Ressac", "artists": [], "availability": "library" });
    octave(
        json!({ "type": "player", "do": "kept", "sources": { "jf:a": { "url": "/a", "origin": "library", "kept": { "localUri": "file:///a" } } } }),
    );
    octave(json!({ "type": "player", "do": "playList", "tracks": [track], "index": 0, "contextId": null }));
    let state = json!({ "status": "playing", "trackKey": "jf:a", "positionMs": 1_000 });
    octave(json!({ "type": "playerNews", "event": { "type": "state", "state": state } }));
}

/// Un téléphone en ligne, sa première sonde faite.
fn phone() -> (TestHost, std::rc::Rc<std::cell::Cell<Health>>) {
    let (host, health) = bench();
    ask(
        &host,
        "start",
        json!({ "onlineIntervalMs": PACE_MS, "onlineFull": true }),
    );
    host.advance(1_000);
    (host, health)
}

#[test]
fn a_full_online_probe_sees_jellyfin_stop_at_rest() {
    let (host, health) = phone();
    let before = jellyfin_probes(&host);
    host.advance(PACE_MS);
    assert_eq!(
        jellyfin_probes(&host),
        before + 1,
        "la sonde en ligne va jusqu'à Jellyfin"
    );
    health.set(Health::JellyfinDown);
    host.advance(PACE_MS + 3_000);
    let view = ask(&host, "view", json!({}));
    assert_eq!(view["data"]["state"], "offline-auto", "{view}");
    assert_eq!(view["data"]["case"], "jellyfin");

    // Le bureau, lui, ne demande que la latence de son serveur.
    let (desktop, _) = bench();
    ask(&desktop, "start", json!({ "onlineIntervalMs": PACE_MS }));
    desktop.advance(1_000);
    let before = jellyfin_probes(&desktop);
    desktop.advance(3 * PACE_MS);
    assert_eq!(jellyfin_probes(&desktop), before);
}

#[test]
fn behind_nothing_leaves_and_coming_back_probes_once() {
    let (host, _) = phone();
    let before = probes(&host);
    app_active(&host, false);
    host.advance(20 * PACE_MS);
    assert_eq!(probes(&host), before, "une demi-heure derrière : aucune sonde");
    app_active(&host, true);
    host.settle();
    assert_eq!(probes(&host), before + 1);
}

#[test]
fn music_and_a_kept_video_silence_the_periodic_probe() {
    let (host, _) = phone();
    music(&host, true);
    let before = probes(&host);
    host.advance(10 * PACE_MS);
    assert_eq!(
        probes(&host),
        before,
        "Octave joue, en ligne : personne n'a à le dire au sondeur"
    );
    music(&host, false);
    // La pause se rapporte au serveur : ce banc ne lui répond pas, et une requête en échec sonde aussi.
    host.advance(5_000);
    let before = probes(&host);
    host.advance(PACE_MS);
    assert_eq!(probes(&host), before + 1, "en pause, la cadence reprend");
    quiet(&host, true);
    let before = probes(&host);
    host.advance(10 * PACE_MS);
    assert_eq!(probes(&host), before, "une vidéo gardée joue");
    quiet(&host, false);
    host.settle();
    assert_eq!(probes(&host), before + 1, "la vidéo gardée s'arrête : on regarde");
}

/// L'écoute continue derrière, d'un titre gardé : le serveur éteint se voit, puis son retour, sans rouvrir l'app.
#[test]
fn listening_behind_sees_the_server_leave_and_come_back() {
    let (host, health) = phone();
    music(&host, true);
    app_active(&host, false);
    host.advance(5_000);
    health.set(Health::Down);
    ask(&host, "suspect", json!({}));
    host.advance(20_000);
    assert_eq!(ask(&host, "view", json!({}))["data"]["state"], "offline-auto");
    health.set(Health::Fine);
    host.advance(40_000);
    assert_eq!(
        ask(&host, "view", json!({}))["data"]["state"],
        "online",
        "la musique garde la sonde éveillée"
    );
}

#[test]
fn a_suspect_probes_at_most_every_two_seconds() {
    let (host, _) = phone();
    host.advance(5_000);
    let before = probes(&host);
    for _ in 0..20 {
        ask(&host, "suspect", json!({}));
    }
    host.settle();
    assert_eq!(probes(&host), before + 1, "vingt échecs d'un coup : une sonde");
    host.advance(2_000);
    ask(&host, "suspect", json!({}));
    host.settle();
    assert_eq!(probes(&host), before + 2);
}
