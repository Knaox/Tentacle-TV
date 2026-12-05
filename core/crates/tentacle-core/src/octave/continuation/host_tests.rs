//! La lecture continue et Enrichir DE BOUT EN BOUT, par la porte : un serveur de test qui déclare (ou non) les
//! capacités du contrat, une file lancée, la demande qui part et la réponse qui s'enfile.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response};

pub(super) fn track(n: usize) -> Value {
    json!({ "key": format!("jf:t{n}"), "jellyfinId": format!("t{n}"), "external": null, "title": format!("Titre {n}"),
        "artists": [], "durationMs": 180_000, "availability": "library", "favorite": false })
}

/// Un serveur de version `version` (1.50.0 : il déclare `music.suggestions` et `music.enrich`).
fn server(version: &str, suggestions: Value) -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        &json!({ "version": version }).to_string(),
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.http.handle(move |request| {
        if request.url.contains("/api/music/suggestions") {
            return Some(Ok(json_response(200, &suggestions.to_string())));
        }
        if request.url.contains("/enrich") {
            return Some(Ok(json_response(
                200,
                r#"{"offered":true,"enabled":true,"suggestions":[]}"#,
            )));
        }
        None
    });
    host
}

pub(super) fn launch(host: &TestHost, tracks: &[Value]) {
    host.ask(json!({ "domain": "octave", "type": "liveGesture", "gesture": {
        "type": "launch", "tracks": tracks, "startIndex": 0, "contextId": "playlist:pl1" } }));
    host.settle();
}

pub(super) fn queue(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "octave", "type": "liveQueue" }))["data"]["queue"].clone()
}

pub(super) fn sent_to(host: &TestHost, part: &str) -> Vec<(HttpMethod, String, Option<Value>)> {
    host.http
        .requests()
        .into_iter()
        .filter(|request| request.url.contains(part))
        .map(|request| {
            let path = request
                .url
                .split_once("/api/")
                .map(|(_, p)| p.to_owned())
                .unwrap_or_default();
            let body = request.body.as_ref().and_then(|b| serde_json::from_slice(b).ok());
            (request.method, path, body)
        })
        .collect()
}

#[test]
fn a_la_fin_de_la_file_cinq_suggestions_s_enfilent_marquees() {
    let five: Vec<Value> = (10..15).map(track).collect();
    let host = server("1.50.0", json!({ "tracks": five, "library": 5, "external": 0 }));
    launch(&host, &[track(1), track(2)]);
    let sent = sent_to(&host, "/api/music/suggestions");
    assert_eq!(sent.len(), 1, "une seule demande");
    let (method, _, body) = &sent[0];
    assert_eq!(*method, HttpMethod::Post);
    let body = body.clone().unwrap();
    assert_eq!(body["count"], 5);
    assert_eq!(body["playlistId"], "pl1");
    assert_eq!(body["seeds"], json!(["jf:t1", "jf:t2"]));
    let q = queue(&host);
    let items = q["items"].as_array().unwrap();
    assert_eq!(items.len(), 7);
    assert!(items[..2].iter().all(|item| item.get("suggested").is_none()));
    assert!(items[2..].iter().all(|item| item["suggested"] == true));
}

#[test]
fn la_repetition_ou_un_serveur_sans_la_capacite_ne_demandent_rien() {
    let host = server("1.49.0", json!({ "tracks": [track(9)] }));
    launch(&host, &[track(1)]);
    assert!(
        sent_to(&host, "/api/music/suggestions").is_empty(),
        "capacité absente : rien n'est appelé"
    );
    let host = server("1.50.0", json!({ "tracks": [track(9)] }));
    host.ask(json!({ "domain": "octave", "type": "liveGesture", "gesture": { "type": "cycleRepeat" } }));
    launch(&host, &[track(1)]);
    assert!(
        sent_to(&host, "/api/music/suggestions").is_empty(),
        "répétition : jamais"
    );
}

#[test]
fn le_reglage_coupe_ne_demande_rien_et_une_reponse_vide_ne_boucle_pas() {
    let host = server("1.50.0", json!({ "tracks": [] }));
    launch(&host, &[track(1), track(2)]);
    assert_eq!(sent_to(&host, "/api/music/suggestions").len(), 1);
    // La même fin de file, un autre geste : pas de nouvel appel.
    host.ask(json!({ "domain": "octave", "type": "liveGesture", "gesture": { "type": "setShuffle", "on": true } }));
    host.settle();
    assert_eq!(sent_to(&host, "/api/music/suggestions").len(), 1);
    let off = server("1.50.0", json!({ "tracks": [track(9)] }));
    off.ask(
        json!({ "domain": "octave", "type": "deviceSettings", "set": { "setting": "continuous", "value": false } }),
    );
    off.settle();
    assert_eq!(off.platform.item("tentacle_octave_continuous").as_deref(), Some("0"));
    launch(&off, &[track(1)]);
    assert!(sent_to(&off, "/api/music/suggestions").is_empty());
}

#[test]
fn la_repetition_choisie_se_retient_et_revient_au_lancement() {
    let host = server("1.50.0", json!({ "tracks": [] }));
    host.ask(json!({ "domain": "octave", "type": "liveGesture", "gesture": { "type": "cycleRepeat" } }));
    host.settle();
    assert_eq!(queue(&host)["repeat"], "all");
    assert_eq!(
        host.platform.item("tentacle_octave_play_modes").as_deref(),
        Some(r#"{"shuffle":false,"repeat":"all"}"#),
        "écrit dans le stockage de l'appareil, la forme du web et du mobile"
    );
    // Un autre appareil (ou un lancement d'avant) avait « un titre » et l'aléatoire : un cœur neuf les reprend.
    let fresh = server("1.50.0", json!({ "tracks": [] }));
    fresh
        .platform
        .set_item("tentacle_octave_play_modes", r#"{"shuffle":true,"repeat":"one"}"#);
    assert_eq!(queue(&fresh)["repeat"], "off");
    let restored = fresh.ask(json!({ "domain": "octave", "type": "playModesRestore" }))["data"].clone();
    assert_eq!(restored, true);
    fresh.settle();
    assert_eq!(
        (queue(&fresh)["repeat"].clone(), queue(&fresh)["shuffle"].clone()),
        (json!("one"), json!(true))
    );
}

#[test]
fn les_gestes_d_enrichir_partent_aux_routes_du_contrat() {
    let host = server("1.50.0", json!({}));
    let ops = [
        json!({ "op": "get" }),
        json!({ "op": "set", "enabled": true }),
        json!({ "op": "refresh" }),
        json!({ "op": "remove", "suggestionId": "s1" }),
        json!({ "op": "block", "suggestionId": "s1" }),
    ];
    for op in ops {
        let mut call = json!({ "domain": "octave", "type": "music", "call": "enrich", "id": "pl1" });
        call.as_object_mut().unwrap().extend(op.as_object().unwrap().clone());
        let told = host.ask(call);
        host.settle();
        assert_eq!(told["data"]["offered"], true, "{told}");
    }
    let sent: Vec<(HttpMethod, String)> = sent_to(&host, "/enrich")
        .into_iter()
        .map(|(method, path, _)| (method, path))
        .collect();
    assert_eq!(
        sent,
        [
            (HttpMethod::Get, "music/playlists/pl1/enrich".to_owned()),
            (HttpMethod::Put, "music/playlists/pl1/enrich".to_owned()),
            (HttpMethod::Post, "music/playlists/pl1/enrich/refresh".to_owned()),
            (
                HttpMethod::Delete,
                "music/playlists/pl1/enrich/suggestions/s1".to_owned()
            ),
            (
                HttpMethod::Post,
                "music/playlists/pl1/enrich/suggestions/s1/block".to_owned()
            ),
        ]
    );
}
