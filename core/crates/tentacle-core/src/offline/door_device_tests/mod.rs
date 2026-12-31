//! L'APPAREIL qu'on emporte et le TIREUR du moteur, par la porte : ce que le réseau, l'app derrière et les
//! réglages laissent partir, sans qu'aucun écran ne soit là.

mod account;
mod follow;
mod gate;
mod pilot;
mod returns;
mod rights;

use serde_json::{Value, json};

use super::door_engine_tests::kit::Bench;
use crate::host::HttpMethod;
use crate::offline::rules::connectivity::facts_named;

/// Ce que l'appareil dit de lui.
fn tell(bench: &Bench, system: &str, network: &str, behind: bool) {
    bench.ask(
        "deviceFacts",
        json!({ "facts": { "system": system, "network": facts_named(network), "behind": behind } }),
    );
}

/// Un téléphone, son réseau dit AVANT que le moteur ouvre sa base : l'ordre d'une vraie app.
fn phone(system: &str, network: &str, limits: Value) -> Bench {
    let bench = Bench::server();
    // Le serveur répond : un réseau qui change se sonde aussitôt.
    let http = &bench.host.http;
    http.json(HttpMethod::Get, "/api/health", 200, r#"{"status":"ok"}"#);
    http.json(
        HttpMethod::Get,
        "/api/jellyfin/System/Info/Public",
        200,
        r#"{"Id":"jf"}"#,
    );
    tell(&bench, system, network, false);
    bench.open(limits);
    bench.events();
    bench
}
