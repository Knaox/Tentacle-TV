//! Le RAPPROCHEMENT de l'état de visionnage au retour en ligne, par la porte :
//! le cœur demande au serveur les titres de l'appareil et applique ce qu'il a
//! vu de plus récent — un tour à la fois, un tour complet par minute au plus,
//! et jamais pour un profil.

use serde_json::{Value, json};

use super::kit::{Bench, enter_profile, final_path, kept, save, source, types};
use super::sync::{Calls, modes, sync, told, unseen};
use crate::host::HttpMethod;
use crate::host::testing::TEST_USER_ID;
use crate::offline::engine::files::FileStore;
use crate::offline::rules::js_date::js_date_to_iso_string;

fn items_path(prefix: &str) -> String {
    format!("{prefix}/Users/{TEST_USER_ID}/Items")
}

/// Ce que le serveur dit d'un titre vu (ou entamé) ailleurs, à `at_ms`.
fn seen(id: &str, played: bool, position_ticks: i64, at_ms: i64) -> Value {
    let date = js_date_to_iso_string(at_ms as f64).expect("une date");
    json!({ "Id": id, "UserData": {
        "Played": played, "PlaybackPositionTicks": position_ticks, "LastPlayedDate": date,
    } })
}

fn full(bench: &Bench) -> Value {
    bench.ask("syncPlaybackState", json!({ "scope": "all", "force": true }))
}

#[test]
fn back_online_the_core_asks_for_the_kept_titles_and_applies_what_the_server_saw_since() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept(&bench, "suite", b"suite");
        let file = kept(&bench, "film", b"film");
        bench.ask(
            "setAutoDelete",
            json!({ "fileId": file, "enabled": true, "delayMinutes": 30 }),
        );
        // Une lecture locale d'il y a une heure ; depuis, le film a été fini ailleurs, la suite entamée.
        save(&bench, "suite", 500, false);
        bench.host.advance(3_600_000);
        let now = bench.host.now_ms();
        let items = json!({ "Items": [
            seen("film", true, 0, now - 60_000),
            seen("suite", false, 9_000, now - 1_800_000),
        ] });
        bench
            .host
            .http
            .json(HttpMethod::Get, &items_path(prefix), 200, &items.to_string());
        // Le rapport de la suite est plus ancien que ce que le serveur a vu : il ne part pas.
        bench.events();
        let mut calls = Calls::start(&bench);
        assert_eq!(full(&bench), json!({ "pushed": 0, "pulled": 2 }));
        // UNE lecture groupée : tous les titres complets de l'appareil, dans l'ordre.
        assert_eq!(
            told(&calls.take(&bench)),
            [(
                HttpMethod::Get,
                format!("{}?ids=film%2Csuite&enableUserData=true", items_path(prefix))
            )]
        );
        assert_eq!(types(&bench.events()), ["playbackChanged"]);
        let film = source(&bench, "film");
        assert_eq!((&film["played"], &film["positionTicks"]), (&json!(true), &json!(0)));
        let next = source(&bench, "suite");
        assert_eq!(
            (&next["played"], &next["positionTicks"]),
            (&json!(false), &json!(9_000))
        );
        // « Vu » chez le serveur arme la suppression comme une lecture — et le cœur purgera seul.
        assert_eq!(film["deleteScheduledAt"], json!(now.div_euclid(1_000) + 30 * 60));
        bench.host.advance(31 * 60_000);
        assert!(!bench.files.exists(&final_path("film")));
        assert_eq!(types(&bench.events()), ["changed"]);
    }
}

#[test]
fn a_full_round_runs_once_a_minute_at_most_unless_forced() {
    let (bench, prefix) = (Bench::server(), "/api/jellyfin");
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    unseen(prefix, &bench, &["film"]);
    let mut calls = Calls::start(&bench);
    assert_eq!(sync(&bench, "all"), json!({ "pushed": 0, "pulled": 0 }));
    assert_eq!(calls.take(&bench).len(), 1);
    // Trente secondes plus tard (un retour au premier plan) : seuls les rapports en attente — aucun.
    bench.host.advance(30_000);
    sync(&bench, "all");
    assert!(calls.take(&bench).is_empty());
    // Un retour en ligne fait toujours le tour complet.
    full(&bench);
    assert_eq!(calls.take(&bench).len(), 1);
    bench.host.advance(60_000);
    sync(&bench, "all");
    assert_eq!(calls.take(&bench).len(), 1);
    // Rien de gardé, rien en file : rien à demander.
    let empty = Bench::direct();
    empty.open(json!({}));
    let mut none = Calls::start(&empty);
    assert_eq!(full(&empty), json!({ "pushed": 0, "pulled": 0 }));
    assert!(none.take(&empty).is_empty());
}

#[test]
fn one_round_at_a_time_and_asking_meanwhile_gives_what_it_did() {
    let (bench, prefix) = (Bench::server(), "/api/jellyfin");
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    save(&bench, "film", 1_000, false);
    // Le serveur redémarre : la lecture groupée attend sur l'échelle de reprises.
    bench.host.http.json(HttpMethod::Get, &items_path(prefix), 503, "{}");
    unseen(prefix, &bench, &["film"]);
    let report_path = format!("{prefix}/UserItems/film/UserData");
    bench.host.http.json(HttpMethod::Post, &report_path, 204, "");
    let first = bench.ask_later("syncPlaybackState", json!({ "scope": "pending" }));
    let second = bench.ask_later("syncPlaybackState", json!({ "scope": "pending" }));
    assert!(first.borrow().is_none() && second.borrow().is_none());
    bench.host.advance(1_000);
    let done = json!({ "pushed": 1, "pulled": 0 });
    assert_eq!(first.borrow().clone().expect("le tour a fini")["data"], done);
    assert_eq!(second.borrow().clone().expect("le second aussi")["data"], done);
    // Un seul rapport est parti.
    assert_eq!(bench.host.http.count(HttpMethod::Post, &report_path), 1);
    assert_eq!(bench.host.alive_tasks(), 0);
}

#[test]
fn nothing_is_read_nor_sent_for_a_profile_and_nothing_before_the_opening() {
    let bench = Bench::server();
    for (kind, fields) in [
        ("pendingReports", json!({})),
        ("syncPlaybackState", json!({ "scope": "all" })),
        ("completeItemIds", json!({})),
    ] {
        assert_eq!(bench.reply(kind, fields)["code"], "offline_closed", "{kind}");
    }
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    save(&bench, "film", 1_000, false);
    assert_eq!(bench.ask("completeItemIds", json!({})), json!(["film"]));
    enter_profile(&bench);
    let mut calls = Calls::start(&bench);
    // Ce qui synchronise la session attend celle du compte.
    assert_eq!(bench.ask("pendingReports", json!({})), json!([]));
    assert_eq!(bench.ask("completeItemIds", json!({})), json!([]));
    assert_eq!(full(&bench), json!({ "pushed": 0, "pulled": 0 }));
    assert!(calls.take(&bench).is_empty(), "rien ne part au nom d'un profil");
}

#[test]
fn a_kept_title_takes_the_resume_set_elsewhere_just_before_it_plays() {
    // Défaut A-3 de la recette : la reprise posée chez Jellyfin APRÈS avoir gardé le titre.
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept(&bench, "film", b"film");
        bench.host.advance(60_000);
        let now = bench.host.now_ms();
        let items = json!({ "Items": [seen("film", false, 520_000_000, now - 1_000)] });
        bench
            .host
            .http
            .json(HttpMethod::Get, &items_path(prefix), 200, &items.to_string());
        // Aucun tour de resynchronisation demandé : la source locale le tire elle-même.
        let film = source(&bench, "film");
        assert_eq!(film["positionTicks"], json!(520_000_000), "{film}");
    }
}
