//! « Supprimer après visionnage », par la porte : « vu » pose l'échéance, le
//! cœur purge SEUL à son heure, jamais sous le lecteur — et tout de suite
//! quand le lecteur se referme sur un titre fini.

use serde_json::json;

use super::kit::{Bench, final_path, kept, save, source, types};
use crate::offline::engine::files::FileStore;

fn auto_delete(bench: &Bench, file: i64, delay_minutes: i64) {
    bench.ask(
        "setAutoDelete",
        json!({ "fileId": file, "enabled": true, "delayMinutes": delay_minutes }),
    );
}

#[test]
fn watched_schedules_the_purge_and_the_title_leaves_alone_at_its_hour() {
    let bench = Bench::server();
    let idle = bench.host.alive_tasks();
    bench.open(json!({}));
    let file = kept(&bench, "film", b"film");
    kept(&bench, "suite", b"suite");
    auto_delete(&bench, file, 30);
    assert_eq!(bench.host.alive_tasks(), idle, "rien n'est dû : rien n'attend");

    // Une progression sans « vu » ne programme rien.
    save(&bench, "film", 1_000, false);
    assert_eq!(source(&bench, "film")["deleteScheduledAt"], json!(null));
    let seen_at = bench.host.now_ms();
    save(&bench, "film", 0, true);
    let due_at = seen_at.div_euclid(1_000) + 30 * 60;
    assert_eq!(source(&bench, "film")["deleteScheduledAt"], json!(due_at));
    assert_eq!(
        bench.host.alive_tasks(),
        idle + 1,
        "un seul réveil : celui de l'échéance"
    );
    // Une seconde écriture ne déplace pas l'échéance déjà posée.
    bench.host.advance(10_000);
    save(&bench, "film", 0, true);
    assert_eq!(source(&bench, "film")["deleteScheduledAt"], json!(due_at));
    bench.events();

    // Avant l'heure : rien, même à la demande.
    bench.host.advance(29 * 60_000);
    assert_eq!(bench.ask("purgeDue", json!({})), 0);
    assert!(bench.events().is_empty());
    assert!(bench.files.exists(&final_path("film")));
    // À l'heure : le cœur purge seul, et l'interface relit ses listes.
    bench.host.advance(60_000);
    assert_eq!(types(&bench.events()), ["changed"]);
    assert!(!bench.files.exists(&final_path("film")));
    let list = bench.ask("list", json!({}));
    assert_eq!(list.as_array().map(Vec::len), Some(1));
    assert_eq!(list[0]["itemId"], "suite");
    assert_eq!(source(&bench, "film"), json!(null));
    assert_eq!(bench.host.alive_tasks(), idle, "plus d'échéance : plus de réveil");
}

#[test]
fn a_title_being_played_is_never_purged_and_the_one_just_finished_leaves_at_once() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = kept(&bench, "film", b"film");
    // « Immédiatement » : l'échéance tombe dès que le titre passe « vu ».
    auto_delete(&bench, file, 0);
    bench.ask("setNowPlaying", json!({ "itemId": "film" }));
    save(&bench, "film", 0, true);
    bench.events();
    // Le lecteur est ouvert dessus : ni la demande, ni les tours du cœur n'y touchent —
    // même une fois le dernier battement vieux de plus d'une minute (app restée derrière).
    assert_eq!(bench.ask("purgeDue", json!({})), 0);
    bench.host.advance(5 * 60_000);
    assert!(bench.files.exists(&final_path("film")));
    assert!(bench.events().is_empty());

    // Le lecteur se referme sur le titre fini : il part tout de suite, malgré sa lecture toute fraîche.
    save(&bench, "film", 0, true);
    bench.events();
    assert_eq!(bench.ask("purgeDue", json!({ "exemptItemId": "film" })), 1);
    assert_eq!(types(&bench.events()), ["changed"]);
    assert!(!bench.files.exists(&final_path("film")));
    assert_eq!(bench.ask("list", json!({})), json!([]));
    assert_eq!(bench.host.alive_tasks(), 0);
}

#[test]
fn a_rewatch_in_progress_is_spared_then_caught_up_at_the_next_round() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = kept(&bench, "film", b"film");
    auto_delete(&bench, file, 0);
    save(&bench, "film", 0, true);
    bench.events();
    // Battement de moins d'une minute : une lecture est tenue pour en cours.
    bench.host.advance(59_000);
    assert_eq!(bench.ask("purgeDue", json!({})), 0);
    assert!(bench.files.exists(&final_path("film")));
    // Le tour suivant du cœur, une minute après l'échéance manquée, le rattrape.
    bench.host.advance(61_000);
    assert_eq!(types(&bench.events()), ["changed"]);
    assert!(!bench.files.exists(&final_path("film")));
}

#[test]
fn restarting_a_watched_title_lifts_its_deadline_and_the_wake() {
    let bench = Bench::server();
    let idle = bench.host.alive_tasks();
    bench.open(json!({}));
    let file = kept(&bench, "film", b"film");
    auto_delete(&bench, file, 30);
    save(&bench, "film", 0, true);
    assert_eq!(bench.host.alive_tasks(), idle + 1);
    // Un re-visionnage : l'échéance ferait disparaître le fichier en pleine lecture.
    bench.ask("restartPlayback", json!({ "itemId": "film" }));
    assert_eq!(source(&bench, "film")["deleteScheduledAt"], json!(null));
    assert_eq!(bench.host.alive_tasks(), idle, "le réveil est arrêté avec l'échéance");
    bench.host.advance(2 * 3_600_000);
    assert!(bench.files.exists(&final_path("film")));

    // Le retour au premier plan rattrape ce qui est dû sans attendre le tour du cœur.
    save(&bench, "film", 0, true);
    bench.ask("setNowPlaying", json!({ "itemId": "film" }));
    bench.host.advance(30 * 60_000 + 5_000);
    assert!(bench.files.exists(&final_path("film")), "le lecteur est ouvert dessus");
    bench.ask("clearNowPlaying", json!({ "itemId": "film" }));
    bench.events();
    bench.ask("sweepRetries", json!({}));
    assert_eq!(types(&bench.events()), ["changed"]);
    assert!(!bench.files.exists(&final_path("film")));
    // Fermer le moteur arrête ce qui attendait.
    bench.ask("engineClose", json!({}));
    assert_eq!(bench.host.alive_tasks(), 0);
}

#[test]
fn reopening_the_engine_catches_up_what_fell_due() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = kept(&bench, "film", b"film");
    auto_delete(&bench, file, 0);
    bench.ask("setNowPlaying", json!({ "itemId": "film" }));
    save(&bench, "film", 0, true);
    bench.host.advance(90_000);
    bench.ask("clearNowPlaying", json!({ "itemId": "film" }));
    assert!(bench.files.exists(&final_path("film")));
    bench.events();
    // Un rechargement de l'app rouvre à l'identique : ce qui est dû part à l'ouverture.
    bench.open(json!({}));
    assert_eq!(types(&bench.events()), ["changed"]);
    assert!(!bench.files.exists(&final_path("film")));
}
