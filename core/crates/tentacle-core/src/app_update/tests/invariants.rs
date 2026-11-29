//! La GRILLE du balayage : chaque combinaison de version, de niveau, de plancher, de
//! canal, de mémoire et d'état d'appareil passe par les propriétés (`properties`).

use super::super::manifest::Level;
use super::super::rule::InstallChannel;
use super::properties::{DEVICES, Properties, check};
use super::{Bench, NOW, manifest, served, store, v};

#[test]
fn the_rule_holds_its_properties_over_the_whole_grid() {
    let installs = [
        InstallChannel::SelfReplace,
        store("mac-app-store"),
        InstallChannel::PackageManager {
            format: "deb".to_owned(),
        },
        InstallChannel::Manual {
            why: "not-writable".to_owned(),
        },
    ];
    let floors = [None, Some("1.0.0"), Some("1.1.0"), Some("2.0.0")];
    let majors = [None, Some("1.1.0"), Some("2.0.0")];
    let served_versions = [None, Some("1.0.0"), Some("1.1.0"), Some("2.0.1")];
    let snoozes = [
        ("", 0),
        ("1.1.0", NOW + 4000),
        ("2.0.0", NOW + 4000),
        ("2.0.0", NOW - 500),
    ];
    let (mut props, mut cases) = (Properties::default(), 0_u64);
    for current in ["0.9.0", "1.0.0", "1.0.5", "1.1.0", "2.0.0-beta.1", "2.0.0"] {
        for version in ["0.9.0", "1.0.0", "1.0.1", "1.1.0", "2.0.0", "2.0.1"] {
            for level in [Level::Normal, Level::Important, Level::Mandatory] {
                for (floor, since) in floors.iter().flat_map(|f| majors.iter().map(move |s| (f, s))) {
                    if since.is_some_and(|since| v(since) > v(version)) {
                        continue; // refusé par la lecture du manifeste
                    }
                    for (channel, with_asset, served_as) in [
                        ("stable", true, 0),
                        ("stable", false, 1),
                        ("beta", true, 2),
                        ("stable", true, 3),
                    ] {
                        let mut m = manifest(version, level);
                        m.channel = channel.to_owned();
                        m.min_version = floor.map(v);
                        m.major_since = since.map(v);
                        if !with_asset {
                            m.assets.clear();
                        }
                        if let Some(served_version) = served_versions[served_as] {
                            m = served(m, "mac-app-store", served_version);
                        }
                        for install in &installs {
                            for (snoozed, until) in snoozes {
                                for (seen, bad, replayed, quiet) in [
                                    (false, false, false, false),
                                    (true, false, false, true),
                                    (false, true, false, false),
                                    (false, false, true, false),
                                    (true, false, false, false),
                                ] {
                                    for (phase, retrying, playing) in DEVICES {
                                        let mut case = Bench::new(current, m.clone()).on(install.clone());
                                        case.memory.snoozed_key = snoozed.to_owned();
                                        case.memory.snoozed_until = until;
                                        if seen {
                                            case.memory.seen_normal = version.to_owned();
                                        }
                                        if bad {
                                            case.memory.bad_versions = vec![version.to_owned()];
                                        }
                                        case.memory.last_issued_at = if replayed { 200 } else { 0 };
                                        case.quiet = quiet;
                                        case.device.phase = phase;
                                        case.device.retrying = retrying;
                                        case.device.playing = playing;
                                        check(&case, &mut props);
                                        cases += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(cases > 500_000, "la grille est trop mince : {cases}");
    assert!(
        props.0.len() >= 25,
        "des propriétés ne sont plus vérifiées : {}",
        props.0.len()
    );
    let broken: Vec<String> = props
        .0
        .iter()
        .filter(|(_, (count, _))| *count > 0)
        .map(|(name, (count, first))| format!("« {name} » : {count} écart(s), ex. {first}"))
        .collect();
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}
