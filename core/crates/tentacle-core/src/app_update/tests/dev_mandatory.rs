//! Le build OBLIGATOIRE du canal de développement (L-15, vague 4L) : la livraison signe un
//! PLANCHER DES BUILDS (`minBuild`) — à la racine pour les archives (Linux), dans l'entrée de
//! TestFlight pour les builds de test d'Apple. En dessous : l'écran plein. Linux l'installe,
//! TestFlight l'ouvre ; une installation de l'App Store n'en entend jamais parler.

use serde_json::json;

use super::super::manifest::{Level, Manifest, StoreEntry, parse_manifest};
use super::super::rule::{ButtonAction, Phase, Prompt};
use super::super::store_origin::{AppleOrigin, MAC_APP_STORE, TESTFLIGHT, reads_public_listing, store_of};
use super::{Bench, manifest, store, v};

/// Un flux `dev` : l'archive de Linux au build `archive` (plancher `archive_floor`), TestFlight
/// qui sert `served` (plancher `served_floor`).
fn feed(archive: u64, archive_floor: u64, served: u64, served_floor: u64) -> Manifest {
    let mut feed = manifest("1.50.0", Level::Mandatory);
    (feed.channel, feed.build, feed.min_build) = ("dev".to_owned(), archive, archive_floor);
    feed.stores.insert(
        TESTFLIGHT.to_owned(),
        StoreEntry {
            version: v("1.50.0"),
            url: "https://beta.itunes.apple.com/v1/app/6760205634".to_owned(),
            build: served,
            min_build: served_floor,
        },
    );
    feed
}

/// Une AppImage du canal `dev` au build `current`.
fn appimage(current: u64, feed: Manifest) -> Bench {
    let mut bench = Bench::new("1.50.0", feed);
    (bench.channel, bench.current_build) = ("dev", current);
    bench
}

/// Une installation de test d'Apple au build `current`.
fn test_install(current: u64, feed: Manifest) -> Bench {
    appimage(current, feed).on(store(TESTFLIGHT))
}

#[test]
fn below_the_build_floor_linux_blocks_and_installs() {
    let verdict = appimage(100, feed(101, 101, 0, 0)).decide();
    assert_eq!(
        (verdict.prompt, verdict.level, verdict.action, verdict.reason),
        (
            Prompt::Block,
            Level::Mandatory,
            ButtonAction::Install,
            "below-min-build"
        )
    );
    // L'écran plein n'attend pas la copie : il la prépare (la jauge) et la pose.
    assert!(verdict.prepare && verdict.install_on_quit && !verdict.can_postpone);
    assert_eq!(verdict.release, "1.50.0+101");
    // Une lecture ne le retient pas ; la mémoire de l'appareil non plus.
    let mut playing = appimage(100, feed(101, 101, 0, 0));
    playing.device.playing = true;
    playing.memory.seen_normal = "1.50.0+101".to_owned();
    playing.quiet = true;
    assert_eq!(playing.decide().prompt, Prompt::Block);
    // Après un échec de préparation : on prévient sans bloquer (la règle de toujours).
    let mut failed = appimage(100, feed(101, 101, 0, 0));
    failed.device.phase = Phase::Failed;
    let failed = failed.decide();
    assert_eq!((failed.prompt, failed.reason), (Prompt::Insist, "mandatory-waiting"));
    // Un build encore plus ancien, un flux qui a monté depuis (le plancher reporté) : bloqué aussi.
    assert_eq!(appimage(50, feed(130, 101, 0, 0)).decide().prompt, Prompt::Block);
}

#[test]
fn at_or_above_the_floor_a_newer_build_is_normal_again() {
    // Le build obligatoire est posé ; le suivant, livré « normal », reporte le plancher.
    let next = appimage(101, feed(130, 101, 0, 0)).ready().decide();
    assert_eq!(
        (next.prompt, next.level, next.reason),
        (Prompt::Propose, Level::Normal, "normal")
    );
    // Exactement au plancher, à jour : rien.
    assert_eq!(appimage(101, feed(101, 101, 0, 0)).decide().reason, "up-to-date");
}

#[test]
fn a_build_the_app_does_not_know_is_never_blocked() {
    // Un paquet sans build compilé (0) reçoit la sortie, sans écran plein.
    let verdict = appimage(0, feed(101, 101, 0, 0)).ready().decide();
    assert_eq!((verdict.prompt, verdict.level), (Prompt::Propose, Level::Normal));
}

#[test]
fn the_build_floor_is_read_on_the_dev_channel_only() {
    let mut stable = feed(101, 101, 0, 0);
    (stable.channel, stable.level) = ("stable".to_owned(), Level::Normal);
    let mut bench = appimage(100, stable);
    bench.channel = "stable";
    assert_eq!(bench.decide().reason, "up-to-date");
}

#[test]
fn below_its_floor_testflight_blocks_and_opens_testflight() {
    let verdict = test_install(100, feed(0, 0, 101, 101)).decide();
    assert_eq!(
        (verdict.prompt, verdict.level, verdict.action, verdict.reason),
        (
            Prompt::Block,
            Level::Mandatory,
            ButtonAction::OpenStore,
            "below-min-build"
        )
    );
    // L'app ne s'installe jamais elle-même.
    assert!(!verdict.prepare && !verdict.install_on_quit && !verdict.can_postpone);
    assert_eq!(verdict.release, "1.50.0+101");
}

#[test]
fn each_floor_concerns_its_own_delivery() {
    // Linux livré obligatoire (plancher des archives à 900) : TestFlight n'en dit rien.
    let mac = test_install(100, feed(900, 900, 101, 0)).decide();
    assert_eq!((mac.prompt, mac.level), (Prompt::Propose, Level::Normal));
    // Et l'inverse : le plancher de TestFlight ne concerne pas l'AppImage.
    let linux = appimage(100, feed(101, 0, 900, 900)).ready().decide();
    assert_eq!((linux.prompt, linux.level), (Prompt::Propose, Level::Normal));
    // TestFlight au plancher, rien de plus récent servi : à jour, même si Linux a monté.
    assert_eq!(
        test_install(900, feed(990, 990, 900, 900)).decide().reason,
        "up-to-date"
    );
}

#[test]
fn an_app_store_install_never_hears_of_testflight_even_when_mandatory() {
    use AppleOrigin::AppStore;
    // Le même binaire arrivé par l'App Store : il ne lit pas le flux `dev`…
    assert!(reads_public_listing(MAC_APP_STORE, AppStore, "dev"));
    assert_eq!(store_of(MAC_APP_STORE, AppStore, "dev"), MAC_APP_STORE);
    // … et, le lirait-il, aucune entrée n'est la sienne : rien, jamais l'écran de TestFlight.
    let verdict = appimage(100, feed(101, 101, 101, 101))
        .on(store(MAC_APP_STORE))
        .decide();
    assert_eq!(
        (verdict.prompt, verdict.reason, verdict.stable_exit),
        (Prompt::None, "store-not-serving", false)
    );
}

#[test]
fn an_app_from_before_the_floor_reads_the_same_feed_as_a_normal_update() {
    // Ce que fait un build d'avant L-15 (1538301) : `minBuild` lui est inconnu — comme un
    // plancher à 0. Le niveau « critical » ne vaut pas pour un build de plus : un avis normal.
    let old = appimage(100, feed(101, 0, 0, 0)).ready().decide();
    assert_eq!(
        (old.prompt, old.level, old.reason),
        (Prompt::Propose, Level::Normal, "normal")
    );
    // Sur Linux, une normale prête se pose de toute façon à la fermeture.
    assert!(old.install_on_quit);
    let test = test_install(100, feed(0, 0, 101, 0)).decide();
    assert_eq!((test.prompt, test.action), (Prompt::Propose, ButtonAction::OpenStore));
}

#[test]
fn the_build_floor_is_read_from_the_signed_text() {
    let text = json!({
        "version": "1.50.0", "build": 101, "minBuild": 101, "channel": "dev", "severity": "critical",
        "issuedAt": 100, "reason": { "fr": "Build obligatoire", "en": "Mandatory build" },
        "stores": { "testflight": { "version": "1.50.0", "build": 101, "minBuild": 101, "url": "https://x.example/t" } },
    });
    let manifest = parse_manifest(&text.to_string()).expect("un manifeste");
    assert_eq!((manifest.min_build, manifest.stores[TESTFLIGHT].min_build), (101, 101));
    // Absent, négatif, en texte : aucun plancher — jamais un refus du flux.
    for odd in [json!(null), json!(-1), json!("101"), json!(1.5)] {
        let mut text = text.clone();
        text["minBuild"] = odd.clone();
        text["stores"]["testflight"]["minBuild"] = odd.clone();
        let manifest = parse_manifest(&text.to_string()).expect("un manifeste");
        assert_eq!(
            (manifest.min_build, manifest.stores[TESTFLIGHT].min_build),
            (0, 0),
            "{odd}"
        );
    }
}
