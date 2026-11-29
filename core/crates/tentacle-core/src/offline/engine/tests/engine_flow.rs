//! L'orchestrateur : places, fins de transfert, reprise — dans les DEUX
//! modes, serveur Tentacle et Jellyfin en direct (`engine.test.ts`,
//! `networkRetry.test.ts`).

use super::engine_bench::{bench, both, cut, direct, done, server, transfer, transfers};
use crate::offline::engine::engine_types::{EngineLimits, EngineOutput, may_start};
use crate::offline::engine::queue::set_expected_size;
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};

#[test]
fn only_one_transfer_runs_at_a_time_unless_the_platform_opens_more_and_never_more_than_four() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let ids: Vec<i64> = (0..6)
            .map(|n| bench.add(&format!("film{n}"), OfflineVariant::Original, n))
            .collect();
        let started = bench.engine.start(provider, 100).expect("démarrage");
        assert_eq!(transfers(&started).len(), 1, "{mode}");
        assert_eq!(bench.row(ids[0]).status, OfflineStatus::Downloading);
        assert_eq!(bench.row(ids[1]).status, OfflineStatus::Queued);
        // La plateforme en ouvre trois le temps d'une suspension : deux de plus partent.
        let limits = EngineLimits {
            parallel: 3,
            ..EngineLimits::default()
        };
        assert_eq!(
            transfers(&bench.engine.set_limits(limits, 110).expect("réglage")).len(),
            2,
            "{mode}"
        );
        // La demande est bornée : on ne sature pas la connexion.
        let greedy = EngineLimits {
            parallel: 50,
            ..EngineLimits::default()
        };
        assert_eq!(
            transfers(&bench.engine.set_limits(greedy, 120).expect("réglage")).len(),
            1,
            "{mode}"
        );
        assert_eq!(bench.engine.pending().ok(), Some(6));
    }
}

#[test]
fn music_has_its_own_lanes_never_next_to_a_film() {
    assert!(may_start(false, 0, 0, 1, 0));
    assert!(!may_start(false, 1, 0, 1, 0));
    // Trois places de musique : des titres ensemble, tant que rien d'autre ne tourne.
    assert!(may_start(true, 2, 2, 1, 3));
    assert!(!may_start(true, 3, 3, 1, 3));
    assert!(!may_start(true, 1, 0, 1, 3), "jamais un titre à côté d'un film");
    assert!(!may_start(false, 1, 1, 1, 3), "jamais un film à côté d'un titre");
    // Sans place de plus (mobile) : la règle commune.
    assert!(!may_start(true, 1, 1, 1, 0));
}

#[test]
fn a_finished_transfer_is_complete_and_frees_the_slot() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let first = bench.add("film", OfflineVariant::Original, 1);
        let second = bench.add("suite", OfflineVariant::Original, 2);
        let (file_id, request) = transfer(&bench.engine.start(provider, 10).expect("démarrage"));
        assert_eq!(file_id, first);
        let after = bench.deliver(first, &request, b"film", 20);
        let row = bench.row(first);
        assert_eq!((row.status, row.bytes_done), (OfflineStatus::Complete, 4), "{mode}");
        assert_eq!(
            bench.files.text("/racine/media/film/original.mkv").as_deref(),
            Some("film")
        );
        // La place libérée va au suivant, dans le même tour.
        assert_eq!(transfer(&after).0, second, "{mode}");
        assert!(after.contains(&EngineOutput::Changed));
    }
}

#[test]
fn a_cut_original_resumes_by_range_where_it_stopped_in_both_modes() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let file = bench.add("film", OfflineVariant::Original, 1);
        set_expected_size(bench.engine.db(), file, 8, 2).expect("taille annoncée");
        let (_, request) = transfer(&bench.engine.start(provider, 10).expect("démarrage"));
        assert_eq!(request.resume_from, 0, "{mode}");
        bench.write(&request, b"film");
        let after = bench.outcome(file, cut(4), 1_000);
        // Une coupure réseau est une pause SYSTÈME datée, pas une erreur.
        let paused = bench.row(file);
        assert_eq!(
            (paused.status, paused.error_code, paused.bytes_done),
            (OfflineStatus::Paused, None, 4),
            "{mode}"
        );
        assert_eq!(paused.next_retry_at, Some(6_000));
        assert!(transfers(&after).is_empty());
        assert_eq!(bench.engine.next_wake_at().ok(), Some(Some(6_000)));
        assert!(bench.engine.held().awaiting_retry && !bench.engine.held().awaiting_server);
        // Avant l'échéance : rien. À l'échéance : la reprise, à l'octet où il en était.
        assert!(
            bench.engine.sweep_retries(5_999).expect("balayage").is_empty(),
            "{mode}"
        );
        let (_, resumed) = transfer(&bench.engine.sweep_retries(6_000).expect("balayage"));
        assert_eq!(resumed.resume_from, 4, "{mode}");
        assert!(
            resumed
                .headers
                .iter()
                .all(|(name, _)| !name.eq_ignore_ascii_case("range"))
        );
        assert!(
            !resumed.url.contains("jeton"),
            "{mode} : le jeton ne va jamais dans l'adresse"
        );
        bench.write(&resumed, b"film");
        bench.outcome(file, done(206), 6_100);
        let row = bench.row(file);
        assert_eq!(
            (row.status, row.bytes_done, row.next_retry_at),
            (OfflineStatus::Complete, 8, None),
            "{mode}"
        );
        assert_eq!(
            bench.files.text("/racine/media/film/original.mkv").as_deref(),
            Some("filmfilm")
        );
    }
}

#[test]
fn two_cuts_without_a_byte_climb_the_ladder_and_a_cut_after_bytes_restarts_it() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let file = bench.add("film", OfflineVariant::Original, 1);
        bench.engine.start(provider, 0).expect("démarrage");
        bench.outcome(file, cut(0), 1_000);
        assert_eq!(
            bench.row(file).next_retry_at,
            Some(6_000),
            "{mode} : première marche, 5 s"
        );
        bench.engine.sweep_retries(6_000).expect("balayage");
        bench.outcome(file, cut(0), 7_000);
        assert_eq!(
            bench.row(file).next_retry_at,
            Some(22_000),
            "{mode} : deuxième marche, 15 s"
        );
        // Des octets arrivent pendant l'essai suivant : le serveur répondait.
        bench.engine.sweep_retries(22_000).expect("balayage");
        bench
            .engine
            .on_driver_bytes(file, 5 * 1024 * 1024, 23_000)
            .expect("progression");
        bench.outcome(file, cut(5 * 1024 * 1024), 24_000);
        assert_eq!(
            bench.row(file).next_retry_at,
            Some(29_000),
            "{mode} : retour à la première marche"
        );
        // Les trois tentatives des vraies erreurs sont intactes.
        assert_eq!(bench.row(file).retry_count, 0);
    }
}

#[test]
fn an_immediate_retry_restarts_in_the_same_turn_and_no_ladder_waits_for_an_event() {
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    let limits = EngineLimits {
        immediate_network_retries: 2,
        ..EngineLimits::default()
    };
    bench.engine.set_limits(limits, 0).expect("réglage");
    bench.engine.start(server(), 0).expect("démarrage");
    // iPhone derrière : un minuteur n'y sonnerait jamais — la relance repart tout de suite.
    let after = bench.outcome(file, cut(0), 1_000);
    assert_eq!(transfers(&after).len(), 1);
    assert_eq!(bench.row(file).status, OfflineStatus::Downloading);

    let mut bench = super::engine_bench::bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    bench.engine.set_network_retry_delays(&[]);
    bench.engine.start(direct(), 0).expect("démarrage");
    bench.outcome(file, cut(0), 1_000);
    let waiting = bench.row(file);
    assert_eq!((waiting.status, waiting.next_retry_at), (OfflineStatus::Paused, None));
    assert_eq!(bench.engine.next_wake_at().ok(), Some(None));
    // Le retour du réseau (un évènement) la relève.
    assert_eq!(
        transfers(&bench.engine.resume_system_pauses(2_000).expect("reprise")).len(),
        1
    );
}

#[test]
fn a_missing_media_is_an_error_and_a_refused_right_depends_on_who_refuses() {
    for (mode, provider) in both() {
        let mut bench = bench();
        let file = bench.add("film", OfflineVariant::Original, 1);
        bench.engine.start(provider, 0).expect("démarrage");
        bench.outcome(file, done(404), 10);
        let row = bench.row(file);
        assert_eq!(
            (row.status, row.error_code.as_deref()),
            (OfflineStatus::Error, Some("unavailable")),
            "{mode}"
        );
        assert_eq!(row.next_retry_at, None, "{mode} : rien à retenter");
    }
    // Le serveur Tentacle répond 404 à un compte sans droit ; son 403 est un jeton à rafraîchir.
    let mut bench = bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    bench.engine.start(server(), 0).expect("démarrage");
    bench.outcome(file, done(403), 10);
    assert_eq!(bench.row(file).status, OfflineStatus::Paused);
    // Jellyfin en direct refuse lui-même (403) : ce n'est pas une coupure à relancer sans fin.
    let mut bench = super::engine_bench::bench();
    let file = bench.add("film", OfflineVariant::Original, 1);
    bench.engine.start(direct(), 0).expect("démarrage");
    bench.outcome(file, done(403), 10);
    assert_eq!(bench.row(file).error_code.as_deref(), Some("unavailable"));
}
