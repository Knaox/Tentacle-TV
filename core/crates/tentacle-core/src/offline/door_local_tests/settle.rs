//! La FIN d'une lecture locale rapportée en direct (vague 4M, M-12 et M-13), par la porte, dans
//! les deux modes : un début et un arrêt que Jellyfin a pris soldent la file de ce titre — rien
//! n'est rejoué, la lecture ne compte pas deux fois ; sinon la file reste, et le tour qui suit la
//! vide quand le serveur répond ; hors ligne, rien ne part et tout attend.

use serde_json::json;

use super::kit::{Bench, kept, save};
use super::sync::{Calls, modes, unseen};
use crate::host::HttpMethod;
use crate::host::testing::TEST_USER_ID;

fn settle(bench: &Bench, item_id: &str, started: bool, stopped: bool) -> serde_json::Value {
    bench.ask(
        "settleLocalPlayback",
        json!({ "itemId": item_id, "liveStarted": started, "liveStopped": stopped }),
    )
}

fn pending(bench: &Bench) -> serde_json::Value {
    bench.ask("pendingReports", json!({}))
}

#[test]
fn a_live_stop_taken_by_jellyfin_settles_the_queue_without_replaying_it() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept(&bench, "film", b"film");
        // Une autre lecture, hors ligne plus tôt, attend encore : le tour de fin l'emporte.
        kept(&bench, "autre", b"autre");
        save(&bench, "autre", 2_000, false);
        bench.host.advance(1_000);
        // La lecture locale en ligne : sa progression est rangée (filet), VUE à la fin.
        save(&bench, "film", 3_000, false);
        save(&bench, "film", 0, true);
        unseen(prefix, &bench, &["autre"]);
        let report = format!("{prefix}/UserItems/autre/UserData");
        bench.host.http.json(HttpMethod::Post, &report, 204, "");
        let played = format!("{prefix}/Users/{TEST_USER_ID}/PlayedItems/film");
        bench.host.http.json(HttpMethod::Post, &played, 200, "{}");
        let mut calls = Calls::start(&bench);
        let answer = settle(&bench, "film", true, true);
        assert_eq!(answer, json!({ "settled": true, "sync": { "pushed": 1, "pulled": 0 } }));
        // Le film n'est JAMAIS rejoué (« marquer comme lu » compterait une lecture de plus) ;
        // l'autre titre en attente part.
        let posts: Vec<String> = calls
            .take(&bench)
            .iter()
            .filter(|request| request.method == HttpMethod::Post)
            .map(|request| request.url.clone())
            .collect();
        assert!(posts.iter().all(|url| !url.contains("/film")), "{posts:?}");
        assert!(posts.iter().any(|url| url.ends_with(&report)), "{posts:?}");
        assert_eq!(bench.host.http.count(HttpMethod::Post, &played), 0);
        assert_eq!(pending(&bench), json!([]));
    }
}

#[test]
fn a_refused_live_report_leaves_the_queue_and_the_round_pushes_it_when_the_server_answers() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept(&bench, "film", b"film");
        save(&bench, "film", 6_000, false);
        // Début pris, arrêt refusé, et le serveur se tait encore : rien n'est perdu, rien ne part.
        assert_eq!(
            settle(&bench, "film", true, false),
            json!({ "settled": false, "sync": { "pushed": 0, "pulled": 0 } })
        );
        assert_eq!(pending(&bench)[0]["positionTicks"], 6_000);
        // Début refusé (commencée hors ligne), arrêt pris : Jellyfin n'a ni date ni compte — la file tient.
        assert_eq!(settle(&bench, "film", false, true)["settled"], false);
        assert_eq!(pending(&bench)[0]["positionTicks"], 6_000);
        // Le serveur répond : la position part, une fois, et la file se vide.
        unseen(prefix, &bench, &["film"]);
        let report = format!("{prefix}/UserItems/film/UserData");
        bench.host.http.json(HttpMethod::Post, &report, 204, "");
        let mut calls = Calls::start(&bench);
        assert_eq!(
            settle(&bench, "film", false, false),
            json!({ "settled": false, "sync": { "pushed": 1, "pulled": 0 } })
        );
        let posts = calls
            .take(&bench)
            .into_iter()
            .filter(|request| request.method == HttpMethod::Post)
            .count();
        assert_eq!(posts, 1);
        assert_eq!(pending(&bench), json!([]));
    }
}

#[test]
fn offline_nothing_leaves_and_the_queue_waits_for_the_network() {
    let bench = Bench::server();
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    save(&bench, "film", 6_000, false);
    // Le mode hors ligne manuel : aucun tour, aucune requête.
    bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    let mut calls = Calls::start(&bench);
    assert_eq!(
        settle(&bench, "film", false, false),
        json!({ "settled": false, "sync": { "pushed": 0, "pulled": 0 } })
    );
    assert!(calls.take(&bench).is_empty(), "rien ne part hors ligne");
    assert_eq!(pending(&bench).as_array().map(Vec::len), Some(1));
}
