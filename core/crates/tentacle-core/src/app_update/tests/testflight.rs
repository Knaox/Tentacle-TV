//! Les builds de TEST d'Apple (K-13) : une installation venue de TestFlight apprend, sur le canal
//! `dev`, qu'un build plus récent y est servi — le bouton ouvre TestFlight, l'avis offre le retour
//! à l'App Store. Une installation de l'App Store n'entend JAMAIS parler de TestFlight, même si son
//! binaire porte un flux `dev` (la reprise d'un binaire testé).

use serde_json::json;

use super::super::manifest::{Level, Manifest, StoreEntry, parse_manifest};
use super::super::rule::{ButtonAction, Prompt};
use super::super::store_origin::{
    AppleOrigin, MAC_APP_STORE, TESTFLIGHT, apple_origin, mac_app_store_url, offers_stable_exit, reads_public_listing,
    store_of, store_page, testflight_url,
};
use super::desk::{Desk, manifest as wire};
use super::{Bench, manifest, store, v};

/// Un flux `dev` : l'archive de Linux au build `archive`, TestFlight qui sert `served`.
fn feed(archive: u64, served: u64) -> Manifest {
    let mut feed = manifest("1.50.0", Level::Normal);
    (feed.channel, feed.build) = ("dev".to_owned(), archive);
    feed.stores.insert(
        TESTFLIGHT.to_owned(),
        StoreEntry {
            version: v("1.50.0"),
            url: "https://beta.itunes.apple.com/v1/app/6760205634".to_owned(),
            build: served,
            min_build: 0,
        },
    );
    feed
}

/// Une installation de test au build `current`, face à ce flux.
fn test_install(current: u64, feed: Manifest) -> Bench {
    let mut bench = Bench::new("1.50.0", feed).on(store(TESTFLIGHT));
    (bench.channel, bench.current_build) = ("dev", current);
    bench
}

#[test]
fn the_receipt_says_where_the_install_comes_from() {
    assert_eq!(apple_origin(None), AppleOrigin::NoReceipt);
    assert_eq!(apple_origin(Some("ProductionSandbox")), AppleOrigin::TestFlight);
    // L'App Store, l'achat en volume, Xcode, un reçu illisible : jamais TestFlight dans le doute.
    for environment in [
        "Production",
        "ProductionVPP",
        "Xcode",
        "",
        "productionsandbox",
        "ProductionSandbox ",
    ] {
        assert_eq!(
            apple_origin(Some(environment)),
            AppleOrigin::AppStore,
            "{environment:?}"
        );
    }
}

#[test]
fn only_a_dev_channel_build_outside_the_app_store_is_a_test_install() {
    use AppleOrigin::{AppStore, NoReceipt, TestFlight};
    assert_eq!(store_of(MAC_APP_STORE, TestFlight, "dev"), TESTFLIGHT);
    // Un paquet posé à la main (aucun reçu) : l'App Store pose toujours le sien.
    assert_eq!(store_of(MAC_APP_STORE, NoReceipt, "dev"), TESTFLIGHT);
    // Le MÊME binaire arrivé par l'App Store : une installation de boutique, rien d'autre.
    assert_eq!(store_of(MAC_APP_STORE, AppStore, "dev"), MAC_APP_STORE);
    assert!(reads_public_listing(MAC_APP_STORE, AppStore, "dev"));
    for origin in [AppStore, TestFlight, NoReceipt] {
        // Crans test et store (aucun flux `dev` compilé) : rien ne change, quel que soit le reçu.
        for channel in ["stable", "beta", ""] {
            assert_eq!(
                store_of(MAC_APP_STORE, origin, channel),
                MAC_APP_STORE,
                "{origin:?} {channel}"
            );
            assert!(!reads_public_listing(MAC_APP_STORE, origin, channel));
        }
        // Les autres canaux gérés ne connaissent pas TestFlight.
        for managed in ["microsoft-store", "deb", "rpm", ""] {
            assert_eq!(store_of(managed, origin, "dev"), managed, "{managed} {origin:?}");
            assert!(!reads_public_listing(managed, origin, "dev"));
        }
    }
    assert!(!reads_public_listing(MAC_APP_STORE, TestFlight, "dev"));
    assert!(!reads_public_listing(MAC_APP_STORE, NoReceipt, "dev"));
}

#[test]
fn a_higher_testflight_build_is_proposed_and_opens_testflight() {
    let verdict = test_install(100, feed(100, 101)).decide();
    assert_eq!(
        (verdict.prompt, verdict.level, verdict.reason),
        (Prompt::Propose, Level::Normal, "normal")
    );
    assert_eq!(verdict.action, ButtonAction::OpenStore);
    assert_eq!(
        (verdict.release.as_str(), verdict.key.as_str()),
        ("1.50.0+101", "1.50.0+101")
    );
    // L'app ne s'installe jamais elle-même : rien à préparer, rien à poser à la fermeture.
    assert!(!verdict.prepare && !verdict.install_on_quit && verdict.can_postpone);
    assert!(verdict.stable_exit && verdict.available);
    // Pendant une lecture, l'avis attend ; « Plus tard » ou déjà vu : plus jamais pour CE build.
    let mut playing = test_install(100, feed(100, 101));
    playing.device.playing = true;
    assert_eq!(playing.decide().reason, "waiting-playback");
    let mut seen = test_install(100, feed(100, 101));
    seen.memory.seen_normal = "1.50.0+101".to_owned();
    assert_eq!(seen.decide().reason, "normal-seen");
    assert_eq!(
        test_install(100, feed(100, 102)).on(store(TESTFLIGHT)).decide().prompt,
        Prompt::Propose
    );
}

#[test]
fn the_build_that_counts_is_the_one_testflight_serves_never_the_archive() {
    // L'archive de Linux est au build 999 ; TestFlight sert encore le nôtre : rien.
    for served in [100, 99, 0] {
        let verdict = test_install(100, feed(999, served)).decide();
        assert_eq!(
            (verdict.prompt, verdict.reason, verdict.available),
            (Prompt::None, "up-to-date", false),
            "{served}"
        );
    }
    // Et l'inverse : une AppImage ne lit que le build de SON archive.
    let mut appimage = Bench::new("1.50.0", feed(100, 999)).ready();
    (appimage.channel, appimage.current_build) = ("dev", 100);
    assert_eq!(appimage.decide().reason, "up-to-date");
    // TestFlight ne sert rien encore (entrée absente) : rien, sans erreur.
    let mut none = feed(999, 0);
    none.stores.clear();
    assert_eq!(test_install(100, none).decide().reason, "store-not-serving");
    // Une VERSION de plus sur TestFlight : la règle de toujours, le nom porte le build.
    let mut next = feed(100, 200);
    next.stores.get_mut(TESTFLIGHT).expect("l'entrée").version = v("1.51.0");
    assert_eq!(test_install(100, next).decide().release, "1.51.0+200");
}

#[test]
fn an_app_store_install_never_hears_about_testflight() {
    // Le binaire du canal dev, installé par l'App Store : sa boutique est « mac-app-store ».
    let mut bench = Bench::new("1.50.0", feed(999, 999)).on(store(MAC_APP_STORE));
    (bench.channel, bench.current_build) = ("dev", 100);
    let verdict = bench.decide();
    assert_eq!((verdict.prompt, verdict.reason), (Prompt::None, "store-not-serving"));
    assert!(!verdict.stable_exit && !verdict.available);
    // Sur `stable`, le build d'une boutique n'est jamais lu, TestFlight compris (aucun paquet macOS
    // ne compile le flux `beta` : TestFlight vit sur `dev`).
    for channel in ["stable", ""] {
        let mut feed = feed(999, 999);
        feed.channel = channel.to_owned();
        let mut bench = Bench::new("1.50.0", feed).on(store(TESTFLIGHT));
        (bench.channel, bench.current_build) = (channel, 100);
        assert_eq!(bench.decide().reason, "up-to-date", "{channel}");
    }
    assert!(offers_stable_exit(&store(TESTFLIGHT)));
    assert!(!offers_stable_exit(&store(MAC_APP_STORE)) && !offers_stable_exit(&store("microsoft-store")));
}

#[test]
fn the_two_pages_are_fixed_addresses() {
    assert_eq!(testflight_url(), "itms-beta://beta.itunes.apple.com/v1/app/6760205634");
    assert_eq!(
        mac_app_store_url("6760205634"),
        "macappstore://apps.apple.com/app/id6760205634?mt=12"
    );
    // TestFlight : jamais l'adresse du flux ; une autre boutique : la fiche qu'il donne.
    assert_eq!(
        store_page(TESTFLIGHT, Some("https://ailleurs.example/x")),
        Some(testflight_url())
    );
    assert_eq!(store_page(TESTFLIGHT, None), Some(testflight_url()));
    assert_eq!(
        store_page(MAC_APP_STORE, Some("https://apps.example/app")).as_deref(),
        Some("https://apps.example/app")
    );
    assert_eq!(store_page(MAC_APP_STORE, Some("")), None);
    assert_eq!(store_page(MAC_APP_STORE, None), None);
}

#[test]
fn the_manifest_reads_the_build_a_store_serves() {
    let text = wire(
        "1.50.0",
        "minor",
        json!({ "channel": "dev", "build": 7, "stores": {
            "testflight": { "version": "1.50.0", "build": 1540000, "url": "https://beta.itunes.apple.com/v1/app/6760205634" },
            "mac-app-store": { "version": "1.49.0", "url": "macappstore://apps.apple.com/app/id6760205634?mt=12" } } }),
    );
    let manifest = parse_manifest(&text).expect("un manifeste");
    assert_eq!(manifest.stores[TESTFLIGHT].build, 1_540_000);
    // Absent (les boutiques de toujours) ou mal formé : 0, « aucun ».
    assert_eq!(manifest.stores[MAC_APP_STORE].build, 0);
    let odd = wire(
        "1.50.0",
        "minor",
        json!({ "stores": { "testflight": { "version": "1.50.0", "build": "x", "url": "https://a.example/" } } }),
    );
    assert_eq!(parse_manifest(&odd).expect("un manifeste").stores[TESTFLIGHT].build, 0);
}

#[test]
fn through_the_door_the_notice_opens_testflight_and_offers_the_app_store() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    let install = json!({ "kind": "store", "store": "testflight" });
    desk.ask(
        "start",
        json!({ "current": "1.50.0", "currentBuild": 100, "feedChannel": "dev", "platformKey": "macos-arm64", "install": install, "enabled": true }),
    );
    let stores = json!({ "channel": "dev", "build": 100, "stores": {
        "testflight": { "version": "1.50.0", "build": 101, "url": "https://beta.itunes.apple.com/v1/app/6760205634" } } });
    let plan = desk.feed(&wire("1.50.0", "minor", stores));
    assert_eq!(
        (&plan["prepare"], &plan["installOnQuit"]),
        (&json!(null), &json!(false))
    );
    let view = desk.view();
    assert_eq!(
        (
            &view["prompt"],
            &view["action"],
            &view["version"],
            &view["stableExit"],
            &view["current"]
        ),
        (
            &json!("propose"),
            &json!("openStore"),
            &json!("1.50.0+101"),
            &json!(true),
            &json!("1.50.0+100")
        )
    );
    desk.commands();
    desk.act(json!({ "kind": "install", "route": "/" }));
    assert_eq!(
        desk.commands(),
        vec![json!({ "kind": "open", "url": testflight_url() })]
    );
    desk.act(json!({ "kind": "openStable" }));
    assert_eq!(
        desk.commands(),
        vec![json!({ "kind": "open", "url": mac_app_store_url("6760205634") })]
    );

    // Une installation de l'App Store face au même flux : aucun avis, et le geste ne fait rien.
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    let install = json!({ "kind": "store", "store": "mac-app-store" });
    desk.ask(
        "start",
        json!({ "current": "1.50.0", "currentBuild": 100, "feedChannel": "dev", "platformKey": "macos-arm64", "install": install, "enabled": true }),
    );
    let stores = json!({ "channel": "dev", "build": 999, "stores": {
        "testflight": { "version": "1.50.0", "build": 999, "url": "https://beta.itunes.apple.com/v1/app/6760205634" } } });
    desk.feed(&wire("1.50.0", "minor", stores));
    let view = desk.view();
    assert_eq!(
        (&view["prompt"], &view["stableExit"], &view["available"]),
        (&json!("none"), &json!(false), &json!(false))
    );
    desk.commands();
    desk.act(json!({ "kind": "openStable" }));
    desk.act(json!({ "kind": "install", "route": "/" }));
    assert_eq!(desk.commands(), Vec::<serde_json::Value>::new());
}
