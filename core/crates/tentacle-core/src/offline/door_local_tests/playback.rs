//! Lire un titre gardé, par la porte : sa source revérifiée sur le disque, sa
//! position écrite puis relue, « vu » qui ne redescend pas, et repartir du début.

use serde_json::json;

use super::kit::{Bench, final_path, kept, save, source, types};
use crate::offline::engine::files::FileStore;

#[test]
fn a_local_intent_before_the_opening_is_refused() {
    let bench = Bench::server();
    let refused = json!({ "status": "refused", "code": "offline_closed" });
    let intents = [
        ("localSource", json!({ "itemId": "film" })),
        (
            "savePlaybackState",
            json!({ "itemId": "film", "positionTicks": 1, "played": false, "queueForSync": true }),
        ),
        ("restartPlayback", json!({ "itemId": "film" })),
        ("setLocalWatched", json!({ "itemIds": ["film"], "played": true })),
        ("setNowPlaying", json!({ "itemId": "film" })),
        ("clearNowPlaying", json!({ "itemId": "film" })),
        ("purgeDue", json!({})),
    ];
    for (kind, fields) in intents {
        assert_eq!(bench.reply(kind, fields), refused, "{kind}");
    }
    assert!(bench.events().is_empty());
}

#[test]
fn a_kept_title_is_read_and_its_position_written_then_read_back() {
    for bench in [Bench::server(), Bench::direct()] {
        bench.open(json!({}));
        let file = kept(&bench, "film", b"film");
        // Un titre qui n'est pas gardé : rien à lire.
        assert_eq!(source(&bench, "ailleurs"), json!(null));

        let fresh = source(&bench, "film");
        assert_eq!(
            fresh,
            json!({
                "fileId": file, "variant": "original", "absolutePath": final_path("film"),
                "subtitleFiles": [], "positionTicks": 0, "played": false,
                "autoDeleteAfterWatch": false, "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null,
                "title": "film", "seriesName": null, "runtimeTicks": null, "indexNumber": null,
                "parentIndexNumber": null, "libraryId": null, "seriesId": null, "audioStreamIndex": null,
            })
        );

        // Les side-cars du disque, triés par nom : la piste par défaut ne change pas d'une lecture à l'autre.
        for name in ["3-fre.srt", "2-eng.srt"] {
            let path = format!("/racine/media/film/subs/{name}");
            bench.files.write_bytes(&path, b"1").expect("écrit");
        }
        save(&bench, "film", 6_000_000_000, false);
        // L'heure de l'écriture : la source relue tire d'abord le serveur (600 ms au plus).
        let saved_at = bench.host.now_ms();
        // La progression n'est pas la liste des transferts : la source du lecteur ne se recharge pas.
        assert_eq!(types(&bench.events()), ["playbackChanged"]);
        let resumed = source(&bench, "film");
        assert_eq!(
            (&resumed["positionTicks"], &resumed["played"]),
            (&json!(6_000_000_000_i64), &json!(false))
        );
        assert_eq!(
            resumed["subtitleFiles"],
            json!([
                { "absolutePath": "/racine/media/film/subs/2-eng.srt", "fileName": "2-eng.srt" },
                { "absolutePath": "/racine/media/film/subs/3-fre.srt", "fileName": "3-fre.srt" },
            ])
        );
        // La liste du compte suit : la barre et l'ordre de « Reprendre ».
        let entry = bench.state("film");
        assert_eq!(
            (&entry["positionTicks"], &entry["lastPlayedAt"]),
            (&json!(6_000_000_000_i64), &json!(saved_at))
        );
    }
}

#[test]
fn watched_never_goes_back_down_by_a_progress_and_restarting_resets_it() {
    let bench = Bench::server();
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    save(&bench, "film", 0, true);
    // Rejoué depuis le début : la position suit, « vu » reste.
    save(&bench, "film", 1_000, false);
    let seen = source(&bench, "film");
    assert_eq!((&seen["positionTicks"], &seen["played"]), (&json!(1_000), &json!(true)));
    bench.events();
    bench.ask("restartPlayback", json!({ "itemId": "film" }));
    assert_eq!(types(&bench.events()), ["playbackChanged"]);
    let again = source(&bench, "film");
    assert_eq!((&again["positionTicks"], &again["played"]), (&json!(0), &json!(false)));

    // Le rond « vu » des fiches : une série entière d'un geste, un seul avis.
    kept(&bench, "suite", b"suite");
    bench.ask(
        "setLocalWatched",
        json!({ "itemIds": ["film", "suite"], "played": true }),
    );
    assert_eq!(types(&bench.events()), ["playbackChanged"]);
    assert_eq!(
        (&source(&bench, "film")["played"], &source(&bench, "suite")["played"]),
        (&json!(true), &json!(true))
    );
    bench.ask("setLocalWatched", json!({ "itemIds": ["suite"], "played": false }));
    assert_eq!(
        (&source(&bench, "film")["played"], &source(&bench, "suite")["played"]),
        (&json!(true), &json!(false))
    );
}

#[test]
fn a_file_gone_or_truncated_is_never_offered_to_the_player() {
    let bench = Bench::server();
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    kept(&bench, "suite", b"suite");
    // Tronqué hors de l'app : l'Original ne fait plus la taille annoncée.
    bench.files.write_bytes(&final_path("film"), b"fi").expect("écrit");
    assert_eq!(source(&bench, "film"), json!(null));
    let broken = bench.state("film");
    assert_eq!(
        (&broken["status"], &broken["errorCode"]),
        (&json!("error"), &json!("integrity"))
    );
    // Supprimé hors de l'app.
    bench.files.remove(&final_path("suite")).expect("retiré");
    assert_eq!(source(&bench, "suite"), json!(null));
    let gone = bench.state("suite");
    assert_eq!(
        (&gone["status"], &gone["errorCode"]),
        (&json!("error"), &json!("missing"))
    );
}
