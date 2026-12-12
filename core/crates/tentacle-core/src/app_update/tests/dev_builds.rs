//! Le canal de DÉVELOPPEMENT : un paquet de dev ne change pas de version, son numéro de build
//! monte — à version égale, un build supérieur est une mise à jour normale. `beta` fait pareil
//! (12/12) ; sur `stable`, le build n'est jamais lu.

use serde_json::json;

use super::super::manifest::{Level, parse_manifest};
use super::super::memory::MEMORY_KEY;
use super::super::release::{check_every_secs, current_label, release_label};
use super::super::rule::{FeedReading, Prompt};
use super::desk::{Desk, manifest as wire};
use super::{Bench, manifest, store, v};

#[test]
fn on_dev_a_higher_build_of_the_same_version_is_a_normal_update() {
    let bench = Bench::new("1.50.0", manifest("1.50.0", Level::Normal)).dev(100, 101);
    let preparing = bench.decide();
    assert_eq!((preparing.prompt, preparing.reason), (Prompt::Propose, "preparing"));
    assert!(preparing.prepare && preparing.install_on_quit && preparing.available);
    let ready = bench.clone().ready().decide();
    assert_eq!((ready.prompt, ready.level), (Prompt::Propose, Level::Normal));
    // La sortie se nomme avec son build : ce que le pilote prépare, ce que l'appareil retient.
    assert_eq!(
        (ready.target, ready.release.as_str(), ready.key.as_str()),
        (Some(v("1.50.0")), "1.50.0+101", "1.50.0+101")
    );
}

#[test]
fn on_dev_the_same_or_a_lower_build_is_nothing() {
    for (current, feed) in [(101, 101), (101, 100), (101, 0), (0, 0)] {
        let verdict = Bench::new("1.50.0", manifest("1.50.0", Level::Normal))
            .dev(current, feed)
            .ready()
            .decide();
        assert_eq!(
            (verdict.prompt, verdict.reason, verdict.available, verdict.prepare),
            (Prompt::None, "up-to-date", false, false),
            "{current} → {feed}"
        );
    }
    // Une app qui ne connaît pas son build (0) reçoit le premier build publié.
    let unknown = Bench::new("1.50.0", manifest("1.50.0", Level::Normal)).dev(0, 5);
    assert!(unknown.ready().decide().available);
    // Une version plus ancienne ne revient jamais, quel que soit son build.
    let older = Bench::new("1.50.1", manifest("1.50.0", Level::Normal)).dev(1, 999);
    assert_eq!(older.ready().decide().reason, "up-to-date");
}

/// Le NIVEAU et `minVersion` parlent d'une version : sans plancher des builds (`dev_mandatory`),
/// un build de plus reste une normale — c'est aussi tout ce qu'une app d'avant L-15 en lit.
#[test]
fn a_rebuild_is_never_more_than_normal_without_a_build_floor() {
    for level in [Level::Important, Level::Mandatory] {
        let mut feed = manifest("1.50.0", level);
        feed.min_version = Some(v("1.50.0"));
        feed.major_since = Some(v("1.50.0"));
        let verdict = Bench::new("1.50.0", feed).dev(100, 101).ready().decide();
        assert_eq!(
            (verdict.prompt, verdict.level),
            (Prompt::Propose, Level::Normal),
            "{level:?}"
        );
    }
    // Une VERSION de plus sur le canal dev garde ses niveaux — et son nom porte le build.
    let critical = Bench::new("1.50.0", manifest("1.51.0", Level::Mandatory)).dev(100, 200);
    let verdict = critical.decide();
    assert_eq!(
        (verdict.prompt, verdict.release.as_str()),
        (Prompt::Block, "1.51.0+200")
    );
}

#[test]
fn on_beta_a_higher_build_of_the_same_version_is_a_normal_update_too() {
    // Une re-livraison du cran test sous le même numéro (12/12, Damien : « beta et dev = pareil »).
    let mut feed = manifest("1.52.0", Level::Normal);
    (feed.channel, feed.build) = ("beta".to_owned(), 1_549_100);
    let mut bench = Bench::new("1.52.0", feed).ready();
    (bench.channel, bench.current_build) = ("beta", 1_548_788);
    let verdict = bench.decide();
    assert_eq!(verdict.prompt, Prompt::Propose, "{}", verdict.reason);
    assert_eq!(verdict.release, "1.52.0+1549100");
    // Le même build (ou un plus ancien) : rien.
    bench.current_build = 1_549_100;
    assert_eq!(bench.decide().reason, "up-to-date");
    assert_eq!(current_label(&v("1.52.0"), 1_549_100, "beta"), "1.52.0+1549100");
    assert_eq!(check_every_secs("beta"), 30 * 60);
}

#[test]
fn on_stable_the_build_is_never_read() {
    // `stable`, et un canal vide (un paquet sans canal compilé).
    for channel in ["stable", ""] {
        let mut feed = manifest("1.50.0", Level::Normal);
        (feed.channel, feed.build) = (channel.to_owned(), 999);
        let mut bench = Bench::new("1.50.0", feed).ready();
        (bench.channel, bench.current_build) = (channel, 1);
        assert_eq!(bench.decide().reason, "up-to-date", "{channel}");
        // Et une version de plus s'y nomme sans build, comme avant.
        let mut newer = manifest("1.50.1", Level::Normal);
        (newer.channel, newer.build) = (channel.to_owned(), 999);
        bench.feed = FeedReading::Verified(Box::new(newer));
        let verdict = bench.decide();
        assert_eq!((verdict.release.as_str(), verdict.key.as_str()), ("1.50.1", "1.50.1"));
    }
    // Une boutique a ses propres builds : sur le canal dev non plus, celui du flux n'y compte pas.
    let mut served = super::served(manifest("1.50.0", Level::Normal), "mac-app-store", "1.50.0");
    (served.channel, served.build) = ("dev".to_owned(), 999);
    let mut on_store = Bench::new("1.50.0", served).on(store("mac-app-store"));
    (on_store.channel, on_store.current_build) = ("dev", 1);
    assert_eq!(on_store.decide().reason, "up-to-date");
    // Un flux `dev` n'est pas celui d'une app `stable`, et inversement.
    let other = Bench::new("1.50.0", manifest("1.50.0", Level::Normal)).dev(1, 2);
    assert_eq!(
        Bench {
            channel: "stable",
            ..other
        }
        .decide()
        .reason,
        "other-channel"
    );
}

#[test]
fn each_dev_build_is_remembered_on_its_own() {
    let bench = Bench::new("1.50.0", manifest("1.50.0", Level::Normal))
        .dev(100, 101)
        .ready();
    // « Plus tard » sur le build 101 : il se tait, le 102 parle de nouveau.
    let mut seen = bench.clone();
    seen.memory.seen_normal = "1.50.0+101".to_owned();
    assert_eq!(seen.decide().reason, "normal-seen");
    assert_eq!(seen.clone().dev(100, 102).decide().prompt, Prompt::Propose);
    // Le build 101 n'a pas démarré : jamais reproposé — le 102, si.
    let mut bad = bench.clone();
    bad.memory.remember_bad("1.50.0+101");
    assert_eq!(bad.decide().reason, "rolled-back");
    assert!(!bad.decide().prepare);
    assert_eq!(bad.dev(100, 102).decide().prompt, Prompt::Propose);
}

#[test]
fn a_release_is_named_by_its_version_and_by_its_build_on_dev_only() {
    assert_eq!(release_label(&v("1.50.0"), 0), "1.50.0");
    assert_eq!(release_label(&v("1.50.0"), 1_538_123), "1.50.0+1538123");
    assert_eq!(current_label(&v("1.50.0"), 1_538_123, "dev"), "1.50.0+1538123");
    assert_eq!(current_label(&v("1.50.0"), 1_538_123, "stable"), "1.50.0");
    assert_eq!(current_label(&v("1.50.0"), 0, "dev"), "1.50.0");
    // Le nom reste une version lisible : le build est une métadonnée SemVer.
    assert_eq!(v("1.50.0+1538123"), v("1.50.0"));
}

#[test]
fn the_build_of_a_manifest_is_additive_and_a_malformed_one_reads_as_unknown() {
    let read = |build: &str| parse_manifest(&format!(r#"{{"version":"1.0.0","channel":"dev"{build}}}"#));
    assert_eq!(read(r#","build":1538123"#).map(|m| m.build), Ok(1_538_123));
    for odd in [
        "",
        r#","build":"12""#,
        r#","build":-4"#,
        r#","build":1.5"#,
        r#","build":null"#,
    ] {
        assert_eq!(read(odd).map(|m| m.build), Ok(0), "{odd}");
    }
}

#[test]
fn through_the_door_a_dev_build_is_prepared_under_its_name_and_rolled_back_alone() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    let start = |build: u64| {
        desk.ask(
            "start",
            json!({ "current": "1.50.0", "currentBuild": build, "feedChannel": "dev",
                "platformKey": "macos-arm64", "install": { "kind": "selfReplace" }, "enabled": true }),
        )
    };
    let dev = |build: u64, issued: i64| {
        wire(
            "1.50.0",
            "minor",
            json!({ "channel": "dev", "build": build, "issuedAt": issued }),
        )
    };
    start(100);
    assert_eq!(desk.view()["current"], "1.50.0+100");
    // Le même build : rien. Le suivant : préparé sous son nom, proposé une fois prêt.
    assert_eq!(desk.feed(&dev(100, 100))["prepare"], json!(null));
    assert_eq!(desk.view()["check"], "upToDate");
    assert_eq!(desk.feed(&dev(101, 101))["prepare"]["version"], "1.50.0+101");
    desk.progress("ready");
    let view = desk.view();
    assert_eq!(
        (&view["prompt"], &view["level"], &view["version"]),
        (&json!("propose"), &json!("normal"), &json!("1.50.0+101"))
    );
    // Il n'a pas démarré : dit, retenu avec son build, jamais reproposé — le 102, si.
    desk.ask("rolledBack", json!({ "version": "1.50.0+101" }));
    assert_eq!(desk.view()["rolledBack"], "1.50.0+101");
    assert!(
        desk.host
            .platform
            .item(MEMORY_KEY)
            .is_some_and(|text| text.contains(r#""badVersions":["1.50.0+101"]"#))
    );
    start(100);
    assert_eq!(desk.feed(&dev(101, 101))["prepare"], json!(null));
    assert_eq!(desk.view()["code"], "rolled-back");
    assert_eq!(desk.feed(&dev(102, 102))["prepare"]["version"], "1.50.0+102");
    // Un pilote d'avant (sans `currentBuild`) : build inconnu, rien ne casse.
    let old = desk.ask(
        "start",
        json!({ "current": "1.50.0", "feedChannel": "stable", "platformKey": "macos-arm64",
            "install": { "kind": "selfReplace" }, "enabled": true }),
    );
    assert_eq!(old["prepare"], json!(null));
    assert_eq!(desk.view()["current"], "1.50.0");
}

#[test]
fn the_dev_and_beta_channels_read_their_feed_every_half_hour_the_others_every_six_hours() {
    assert_eq!((check_every_secs("dev"), check_every_secs("beta")), (30 * 60, 30 * 60));
    for channel in ["stable", ""] {
        assert_eq!(check_every_secs(channel), 6 * 60 * 60, "{channel}");
    }
}
