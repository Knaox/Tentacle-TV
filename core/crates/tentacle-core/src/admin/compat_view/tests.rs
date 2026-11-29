use std::cmp::Ordering;

use serde_json::{Value, json};

use super::*;

const TZ: i32 = 60;

fn feature(id: &str, area: &str, state: &str, probe: Value) -> Value {
    json!({ "id": id, "area": area, "critical": false, "label": { "fr": format!("Fonction {id}"), "en": format!("Feature {id}") },
            "state": state, "note": null, "since": null, "probe": probe })
}

fn present() -> Value {
    json!({ "state": "present", "missing": [] })
}

#[test]
fn versions_compare_by_numbers() {
    assert_eq!(compare_versions("10.11.11", "10.11.2"), Ordering::Greater);
    assert_eq!(compare_versions("10.11", "10.11.0"), Ordering::Equal);
    assert_eq!(compare_versions("v10.10.7", "10.11.0"), Ordering::Less);
    assert_eq!(compare_versions("illisible", "10.11.0"), Ordering::Less);
}

#[test]
fn the_bench_server_is_compatible_and_up_to_date() {
    let report = json!({
        "installed": { "version": "10.11.11", "status": "compatible", "reason": "tested",
                       "basis": { "version": "10.11.11", "verdict": "compatible", "ranAt": "2026-11-13T09:00:00.000Z" },
                       "tentacleTooOld": false, "minTentacle": null, "probes": "ok", "serverName": "485f788f0507",
                       "features": [feature("login", "auth", "ok", present()), feature("play", "playback", "ok", present())] },
        "latest": { "version": "10.11.11", "status": "compatible", "reason": "tested", "basis": null, "newer": false,
                    "tentacleTooOld": false, "features": [], "url": "https://github.com/jellyfin/jellyfin/releases/tag/v10.11.11",
                    "publishedAt": "2026-10-28T12:00:00.000Z" },
        "manifest": { "revision": 7, "generatedAt": "2026-11-13T10:00:00.000Z", "source": "remote", "remoteError": null,
                      "testedVersions": ["10.11.11"], "areas": { "auth": { "fr": "Connexion", "en": "Sign-in" } } }
    });
    let view = compat_view(&report, "fr", TZ);
    let installed = view.installed.verdict.as_ref().unwrap();
    assert_eq!(
        (installed.tone.as_str(), installed.label_key.as_str()),
        ("success", "statusCompatible")
    );
    assert_eq!(
        installed.explain,
        text("explainCompatible", &[("date", "13 nov. 2026".into())])
    );
    assert_eq!(
        view.installed.probes,
        Some(text(
            "probesSummary_other",
            &[("count", "2".into()), ("present", "2".into()), ("checked", "2".into())]
        ))
    );
    assert!(!view.installed.probes_warn);
    assert_eq!(view.latest.situation, "current");
    assert_eq!(view.latest.published.as_deref(), Some("28 oct. 2026"));
    assert!(!view.show_latest);
    assert!(view.flagged.is_empty());
    assert_eq!(view.groups[0].area, "Connexion");
    assert_eq!(view.groups[1].area, "playback");
    assert_eq!(view.show_all, text("featuresShowAll_other", &[("count", "2".into())]));
    assert_eq!(view.footer.key, "manifestLine");
    assert!(
        view.footer
            .values
            .contains(&("source".into(), "@manifestSourceRemote".into()))
    );
}

#[test]
fn a_partial_version_says_its_gaps_and_the_table_flags_what_to_watch() {
    let gaps: Vec<Value> = (1..=5)
        .map(|i| feature(&format!("g{i}"), "playback", "partial", Value::Null))
        .collect();
    let mut installed_features = gaps.clone();
    installed_features.push(feature(
        "probe",
        "playback",
        "ok",
        json!({ "state": "missing", "missing": ["/Items/X"] }),
    ));
    let report = json!({
        "installed": { "version": "10.10.7", "status": "partial", "reason": "tested", "basis": null,
                       "tentacleTooOld": true, "minTentacle": "1.40.0", "probes": "ok", "features": installed_features },
        "latest": { "version": "10.11.11", "status": "presumed", "reason": "line", "newer": true,
                    "basis": { "version": "10.11.10", "verdict": "partial" }, "tentacleTooOld": false,
                    "features": [feature("new", "playback", "fail", Value::Null)], "url": "u", "publishedAt": null },
        "manifest": { "revision": 7, "generatedAt": null, "source": "embedded", "testedVersions": ["10.10.7"], "areas": {} }
    });
    let view = compat_view(&report, "fr", TZ);
    let installed = view.installed.verdict.as_ref().unwrap();
    assert_eq!(
        installed.explain,
        text("explainPartial_other", &[("count", "5".into())])
    );
    assert_eq!(installed.gaps.len(), 3);
    assert_eq!(
        installed.gaps_more,
        Some(text("gapsMore_other", &[("count", "2".into())]))
    );
    assert_eq!(installed.tentacle_too_old.as_deref(), Some("1.40.0"));
    assert!(view.installed.probes_warn);
    assert_eq!(view.installed.probes_missing.as_deref(), Some("Fonction probe"));
    let latest = view.latest.verdict.as_ref().unwrap();
    assert_eq!(latest.explain.values[1], ("basisStatus".into(), "@basisPartial".into()));
    assert_eq!(view.latest.situation, "update");
    assert!(view.show_latest);
    // Les 5 incomplètes, la sonde absente, et la nouveauté en échec sur la dernière.
    let flagged: Vec<&str> = view.flagged[0].rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(flagged, vec!["g1", "g2", "g3", "g4", "g5", "probe", "new"]);
    let new = view.groups[0].rows.iter().find(|r| r.id == "new").unwrap();
    assert_eq!(
        (new.installed.as_str(), new.probe.as_str(), new.latest.as_str()),
        ("n/a", "n/a", "fail")
    );
    assert_eq!(view.footer.key, "manifestLineNoDate");
}

#[test]
fn an_unreachable_jellyfin_and_a_silent_github_say_so() {
    let report = json!({ "installed": null, "installedError": "rejected", "latest": null, "latestError": "rate-limited", "manifest": null });
    let view = compat_view(&report, "en", TZ);
    assert_eq!(view.installed.failure_key.as_deref(), Some("installedRejected"));
    assert_eq!(view.latest.unknown_key.as_deref(), Some("latestRateLimited"));
    assert_eq!(view.footer.key, "manifestEmpty");
    assert_eq!(view.head_installed, text("compatInstalled", &[]));
    assert!(view.groups.is_empty());
}
