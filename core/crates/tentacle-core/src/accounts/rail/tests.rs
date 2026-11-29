//! Le rail par profil, face aux cas communs écrits par le TypeScript
//! (`railProfiles.parity.test.ts`). Ce que chaque geste écrit se compare à
//! l'octet près.

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::*;
use crate::family::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Step {
    Toggle { entry_key: String },
    ShowAll,
    SetOrder { order: Vec<String> },
    ResetOrder,
    CompleteSetup { user_id: String, layout: RailLayout },
    SkipSetup { user_id: String },
    ReopenSetup { user_id: String },
    ApplyLayoutTo { from: String, to: Vec<String> },
    NoteLibraryCount { user_id: String, count: f64 },
    Identity { identity: Option<String> },
}

#[derive(Deserialize)]
struct Stored {
    profiles: Option<String>,
    device: Option<String>,
    libraries: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    Parse {
        profiles: Option<String>,
        device: Option<String>,
        libraries: Option<String>,
    },
    Store {
        initial: Stored,
        identity: Option<String>,
        steps: Vec<Step>,
    },
    Decide {
        previous: Option<RailSetupLatch>,
        input: RailSetupInput,
    },
    Pending {
        setup_done: bool,
        last_library_count: Option<i64>,
    },
    LayoutFromSetup {
        current: RailLayout,
        catalog_keys: Vec<String>,
        choice: RailSetupChoice,
    },
    Targets {
        profiles: Option<Vec<RailSetupProfile>>,
        identity: Option<String>,
    },
}

/// Ce que le magasin montre après un geste.
fn seen(store: &RailStore, identity: Option<&str>, write: Option<RailWrite>) -> Value {
    let active = store.active(identity);
    value!({
        "libraryCount": active.identity.as_deref().and_then(|identity| store.library_count(identity)),
        "active": active,
        "written": write.into_iter().collect::<Vec<_>>(),
    })
}

fn run_store(initial: &Stored, mut identity: Option<String>, steps: Vec<Step>) -> Value {
    let mut store = RailStore::read(
        initial.profiles.as_deref(),
        initial.device.as_deref(),
        initial.libraries.as_deref(),
    );
    let mut snapshots = vec![seen(&store, identity.as_deref(), None)];
    for step in steps {
        let active = identity.as_deref();
        let write = match step {
            Step::Toggle { entry_key } => store.toggle(active, &entry_key),
            Step::ShowAll => store.show_all(active),
            Step::SetOrder { order } => store.set_order(active, &order),
            Step::ResetOrder => store.reset_order(active),
            Step::CompleteSetup { user_id, layout } => store.complete_setup(&user_id, &layout),
            Step::SkipSetup { user_id } => store.skip_setup(&user_id),
            Step::ReopenSetup { user_id } => store.reopen_setup(&user_id),
            Step::ApplyLayoutTo { from, to } => store.apply_layout_to(&from, &to),
            // `Number.isInteger(count)` : un nombre à virgule n'est pas retenu.
            #[allow(clippy::cast_possible_truncation)]
            Step::NoteLibraryCount { user_id, count } if count.fract() == 0.0 => {
                store.note_library_count(&user_id, count as i64)
            }
            Step::NoteLibraryCount { .. } => None,
            Step::Identity { identity: next } => {
                identity = next;
                None
            }
        };
        snapshots.push(seen(&store, identity.as_deref(), write));
    }
    Value::Array(snapshots)
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("accounts/rail.cases.json");
    assert!(cases.len() >= 180, "le jeu de cas communs est trop mince");
    for case in cases {
        let got = match case.input {
            Op::Parse {
                profiles,
                device,
                libraries,
            } => {
                let rails = parse_profile_rails(profiles.as_deref());
                value!({
                    "written": serialize_profile_rails(&rails),
                    "rails": rails,
                    "device": parse_device_rail(device.as_deref()),
                    "counts": parse_library_counts(libraries.as_deref()),
                })
            }
            Op::Store {
                initial,
                identity,
                steps,
            } => run_store(&initial, identity, steps),
            Op::Decide { previous, input } => value!({
                "status": decide_rail_setup(&input),
                "latch": settle_rail_setup(previous.as_ref(), &input),
            }),
            Op::Pending {
                setup_done,
                last_library_count,
            } => json(is_rail_setup_pending(setup_done, last_library_count)),
            Op::LayoutFromSetup {
                current,
                catalog_keys,
                choice,
            } => json(rail_layout_from_setup(&current, &catalog_keys, &choice)),
            Op::Targets { profiles, identity } => json(rail_setup_target_ids(profiles.as_deref(), identity.as_deref())),
        };
        assert_parity(&got, &case.expected, &case.name);
    }
}

#[test]
fn a_profile_without_an_entry_inherits_the_device_layout() {
    let device = r#"{"masquees":["favorites"]}"#;
    let mut store = RailStore::read(None, Some(device), None);
    let inherited = store.active(Some("lea"));
    assert_eq!(
        (inherited.masquees.as_slice(), inherited.setup_done),
        (&["favorites".to_owned()][..], false)
    );
    // Son premier geste écrit SON entrée ; la disposition d'appareil (celle de la LG) ne bouge pas.
    let write = store.toggle(Some("lea"), "library:a").expect("une écriture");
    assert_eq!(write.key, "tentacle_tv_rail_profiles");
    assert_eq!(write.value, r#"{"lea":{"masquees":["favorites","library:a"]}}"#);
    assert_eq!(serialize_device_rail(&store.device), device);
}
