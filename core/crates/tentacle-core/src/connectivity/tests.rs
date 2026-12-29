//! Le sondeur, sur un faux serveur dont on règle la santé.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

/// Ce que le faux serveur répond : 200, 500, ou une base en migration.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Health {
    Fine,
    Down,
    Migrating,
    /// Le serveur répond, son relais vers Jellyfin rend 502 (Jellyfin arrêté).
    JellyfinDown,
    /// Le serveur répond, la requête du relais n'aboutit pas (délai, transport).
    JellyfinSilent,
}

pub(super) fn bench() -> (TestHost, Rc<Cell<Health>>) {
    let host = TestHost::with_server_session();
    let health = Rc::new(Cell::new(Health::Fine));
    let read = health.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        if path == "/api/health" {
            return Some(Ok(match read.get() {
                Health::Fine | Health::JellyfinDown | Health::JellyfinSilent => {
                    json_response(200, r#"{"status":"ok"}"#)
                }
                Health::Down => json_response(500, "{}"),
                Health::Migrating => json_response(
                    200,
                    &json!({ "database": { "state": "migrating", "progress": { "percent": 40 } } }).to_string(),
                ),
            }));
        }
        if path.ends_with("/System/Info/Public") {
            if read.get() == Health::JellyfinDown {
                return Some(Ok(json_response(502, "")));
            }
            if read.get() == Health::JellyfinSilent {
                return Some(Err(crate::host::TransportError::Timeout));
            }
            return Some(Ok(json_response(200, r#"{"Id":"jf"}"#)));
        }
        None
    });
    (host, health)
}

pub(super) fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("connectivity"));
    intent.insert("type".to_owned(), json!(kind));
    host.ask(Value::Object(intent))
}

#[test]
fn checking_then_online_then_offline_after_two_failures_with_the_server_case() {
    let (host, health) = bench();
    let started = ask(&host, "start", json!({ "onlineIntervalMs": 90_000 }));
    assert_eq!(started["data"]["state"], "checking", "{started}");
    host.advance(1_000);
    assert_eq!(ask(&host, "view", json!({}))["data"]["state"], "online");
    health.set(Health::Down);
    let once = ask(&host, "probe", json!({}));
    assert_eq!(
        once["data"]["state"], "online",
        "une seule sonde ne fait pas basculer : {once}"
    );
    let twice = ask(&host, "probe", json!({}));
    assert_eq!(twice["data"]["state"], "offline-auto", "{twice}");
    assert_eq!(twice["data"]["case"], "server");
    assert_eq!(twice["data"]["copy"]["titleKey"], "errors:connectivityServerTitle");
    // Revenu : la confirmation et le temps de séjour passés, en ligne de nouveau.
    health.set(Health::Fine);
    host.advance(30_000);
    let back = ask(&host, "view", json!({}));
    assert_eq!(back["data"]["state"], "online", "{back}");
    assert!(back["data"]["case"].is_null());
}

#[test]
fn a_probe_before_start_sets_no_cadence_and_start_sets_the_platform_one() {
    let (host, _) = bench();
    let probes = |host: &TestHost| host.http.count(HttpMethod::Get, "/api/health");
    // Un autre domaine demande une sonde, l'app n'a pas démarré le sondeur : une sonde, et rien après elle.
    let once = ask(&host, "probe", json!({}));
    assert_eq!(once["data"]["state"], "online", "{once}");
    let before = probes(&host);
    host.advance(1_000);
    assert_eq!(probes(&host), before, "aucune sonde périodique sans `start`");
    // Démarré ensuite, il prend la cadence de la plateforme.
    ask(&host, "start", json!({ "onlineIntervalMs": 90_000 }));
    host.advance(1_000);
    let started = probes(&host);
    host.advance(80_000);
    assert_eq!(probes(&host), started, "pas avant la cadence dite");
    host.advance(20_000);
    assert_eq!(probes(&host), started + 1, "une sonde par cadence");
}

#[test]
fn a_migrating_server_is_not_down_and_is_shown_only_if_declared() {
    let (host, health) = bench();
    health.set(Health::Migrating);
    ask(&host, "start", json!({}));
    host.advance(1_000);
    let view = ask(&host, "view", json!({}));
    assert_eq!(view["data"]["state"], "online", "{view}");
    // Le faux serveur ne déclare pas `server.databaseMigration` : rien n'est montré.
    assert!(view["data"]["migration"].is_null());
}

#[test]
fn the_manual_mode_is_kept_on_the_device_under_its_old_key() {
    let (host, _) = bench();
    ask(&host, "start", json!({}));
    ask(&host, "setManual", json!({ "on": true }));
    let view = ask(&host, "view", json!({}));
    assert_eq!(view["data"]["state"], "offline-manual");
    assert_eq!(host.platform.item("tentacle_offline_manual").as_deref(), Some("1"));
}

#[test]
fn jellyfin_down_behind_a_live_server_says_jellyfin_not_the_server() {
    let (host, health) = bench();
    ask(&host, "start", json!({ "onlineIntervalMs": 90_000 }));
    host.advance(1_000);
    health.set(Health::JellyfinDown);
    ask(&host, "probe", json!({}));
    let twice = ask(&host, "probe", json!({}));
    assert_eq!(twice["data"]["state"], "offline-auto", "{twice}");
    assert_eq!(
        twice["data"]["case"], "jellyfin",
        "un 502 du relais n'est pas le serveur muet : {twice}"
    );
    assert_eq!(twice["data"]["copy"]["titleKey"], "errors:connectivityJellyfinTitle");
}

/// L'avis bref du passage hors ligne : une fois par bascule, et de nouveau quand la cause change.
#[test]
fn each_switch_offline_and_each_new_cause_is_said_once() {
    let (host, health) = bench();
    let occasion = |host: &TestHost| ask(host, "view", json!({}))["data"]["occasion"].clone();
    ask(&host, "start", json!({ "onlineIntervalMs": 90_000 }));
    host.advance(1_000);
    assert_eq!(occasion(&host), json!(null), "en ligne : rien à dire");
    health.set(Health::Down);
    ask(&host, "probe", json!({}));
    ask(&host, "probe", json!({}));
    assert_eq!(occasion(&host), "1:server");
    ask(&host, "probe", json!({}));
    assert_eq!(occasion(&host), "1:server", "toujours la même panne");
    health.set(Health::JellyfinDown);
    ask(&host, "probe", json!({}));
    assert_eq!(occasion(&host), "1:jellyfin", "la cause a changé");
    ask(&host, "setManual", json!({ "on": true }));
    assert_eq!(occasion(&host), json!(null), "choisi : jamais annoncé");
    ask(&host, "setManual", json!({ "on": false }));
    health.set(Health::Fine);
    host.advance(30_000);
    assert_eq!(occasion(&host), json!(null));
    health.set(Health::Down);
    host.advance(15_000);
    ask(&host, "probe", json!({}));
    ask(&host, "probe", json!({}));
    let again = occasion(&host);
    assert!(
        again
            .as_str()
            .is_some_and(|said| said.ends_with(":server") && said != "1:server"),
        "{again}"
    );
}

#[test]
fn a_silent_relay_behind_a_live_server_is_jellyfin_too() {
    // UNE règle (`jellyfin_failure`) : le serveur vient de répondre, la panne est celle de Jellyfin,
    // que le relais rende 502 (essai ci-dessus) ou n'aboutisse pas.
    let (host, health) = bench();
    ask(&host, "start", json!({ "onlineIntervalMs": 90_000 }));
    host.advance(1_000);
    health.set(Health::JellyfinSilent);
    ask(&host, "probe", json!({}));
    let twice = ask(&host, "probe", json!({}));
    assert_eq!(twice["data"]["state"], "offline-auto", "{twice}");
    assert_eq!(twice["data"]["case"], "jellyfin", "{twice}");
}

#[test]
fn in_direct_the_server_case_names_jellyfin_never_a_tentacle_server() {
    // Connexion directe, Jellyfin arrêté (banc O, 29/11) : l'avis disait « Le serveur Tentacle est hors ligne ».
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        path_and_query(&request.url)
            .ends_with("/System/Info/Public")
            .then_some(Err(crate::host::TransportError::Unreachable))
    });
    ask(&host, "start", json!({}));
    // La sonde directe passe par l'échelle de reprises : le temps de l'essai avance, la confirmation suit.
    for _ in 0..6 {
        host.advance(5_000);
    }
    let twice = ask(&host, "view", json!({}));
    assert_eq!(twice["data"]["state"], "offline-auto", "{twice}");
    assert_eq!(twice["data"]["case"], "server", "{twice}");
    assert_eq!(twice["data"]["copy"]["titleKey"], "errors:connectivityJellyfinTitle");
    assert_eq!(twice["data"]["copy"]["hintKey"], "errors:connectivityJellyfinAloneHint");
}
