//! Le magasin dit en mots (`stillWatchingStore.test.ts`), puis la parité sur
//! des suites de gestes — le stockage et le serveur sont joués par le banc.

use serde::Deserialize;
use serde_json::{Value, json};

use super::settings::{DEFAULT_STILL_WATCHING_SETTINGS, StillWatchingSettings};
use super::store::{
    STILL_WATCHING_CACHE_KEY, StillWatchingResyncStep, StillWatchingSnapshot, StillWatchingStore,
    read_still_watching_cache, still_watching_cache_json,
};
use crate::parity;
use crate::playback::recovery::parity_json::assert_same_json;

const ACCOUNT: StillWatchingSettings = StillWatchingSettings {
    enabled: false,
    after_ms: 3_600_000.0,
    countdown_ms: 30_000.0,
};

fn account_response() -> Value {
    json!({ "stored": true, "settings": ACCOUNT })
}

#[test]
fn without_a_local_copy_the_defaults_and_the_feature_stays_silent() {
    let store = StillWatchingStore::new(None);
    let silent = StillWatchingSnapshot {
        supported: false,
        settings: DEFAULT_STILL_WATCHING_SETTINGS,
    };
    assert_eq!(store.read_snapshot(), silent);
    assert_eq!(read_still_watching_cache(Some("pas du JSON")), silent);
    assert_eq!(STILL_WATCHING_CACHE_KEY, "tentacle_still_watching");
}

#[test]
fn the_account_read_back_wins_and_the_local_copy_keeps_it_for_offline() {
    let mut store = StillWatchingStore::new(None);
    assert_eq!(store.resync_step(), StillWatchingResyncStep::Read);
    let written = store.resync_read(Some(&account_response())).expect("la copie change");
    assert_eq!(
        written,
        r#"{"supported":true,"settings":{"enabled":false,"afterMs":3600000,"countdownMs":30000}}"#
    );
    // Un autre lecteur, hors ligne, lit la copie.
    let mut offline = StillWatchingStore::new(Some(&written));
    assert_eq!(offline.resync_read(None), None);
    assert_eq!(
        offline.read_snapshot(),
        StillWatchingSnapshot {
            supported: true,
            settings: ACCOUNT
        }
    );
}

#[test]
fn a_write_is_optimistic_and_pushed_again_when_the_server_was_unreachable() {
    let mut store = StillWatchingStore::new(None);
    let outcome = store.set(&json!({ "enabled": false }));
    assert!(outcome.write.is_some());
    assert!(!outcome.push.enabled);
    assert!(!store.read_snapshot().settings.enabled);
    store.write_settled(false);
    // La relecture pousse d'abord l'écriture en attente, sans relire le compte.
    assert_eq!(
        store.resync_step(),
        StillWatchingResyncStep::Push { settings: outcome.push }
    );
    // Le serveur qui l'a prise connaît le réglage.
    assert!(store.resync_pushed(true).is_some());
    assert!(store.read_snapshot().supported);
    assert_eq!(store.resync_step(), StillWatchingResyncStep::Read);
}

#[test]
fn a_server_without_the_capability_turns_the_feature_off_copy_included() {
    let proven = still_watching_cache_json(&StillWatchingSnapshot {
        supported: true,
        settings: DEFAULT_STILL_WATCHING_SETTINGS,
    });
    let mut store = StillWatchingStore::new(Some(&proven));
    assert!(store.read_snapshot().supported);
    let written = store.mark_unsupported().expect("la copie change");
    assert!(written.starts_with(r#"{"supported":false,"#));
    assert_eq!(store.mark_unsupported(), None);
}

#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
enum Event {
    Set {
        patch: Value,
        #[serde(rename = "writeOk")]
        write_ok: bool,
    },
    Resync {
        offline: bool,
        remote: Value,
        #[serde(rename = "writeOk")]
        write_ok: bool,
    },
    MarkUnsupported,
    Rehydrate {
        raw: Option<String>,
    },
}

#[derive(Deserialize)]
struct Input {
    cache: Option<String>,
    events: Vec<Event>,
}

fn play(input: &Input) -> Value {
    let mut stored = input.cache.clone();
    let mut store = StillWatchingStore::new(stored.as_deref());
    let initial = store.read_snapshot();
    let mut steps = Vec::new();
    for event in &input.events {
        let mut pushed = Vec::new();
        let mut reads = 0;
        let written = match event {
            Event::Set { patch, write_ok } => {
                let outcome = store.set(patch);
                pushed.push(outcome.push);
                store.write_settled(*write_ok);
                outcome.write
            }
            Event::Resync {
                offline,
                remote,
                write_ok,
            } => match store.resync_step() {
                StillWatchingResyncStep::Push { settings } => {
                    pushed.push(settings);
                    store.resync_pushed(*write_ok)
                }
                StillWatchingResyncStep::Read => {
                    reads += 1;
                    store.resync_read((!offline).then_some(remote))
                }
            },
            Event::MarkUnsupported => store.mark_unsupported(),
            Event::Rehydrate { raw } => {
                stored.clone_from(raw);
                store.rehydrate(stored.as_deref())
            }
        };
        // Une copie qui change s'écrit, et prévient les abonnés — une fois.
        let notified = u8::from(written.is_some());
        if written.is_some() {
            stored = written;
        }
        steps.push(json!({
            "snapshot": store.read_snapshot(),
            "stored": stored,
            "notified": notified,
            "pushed": pushed,
            "reads": reads,
        }));
    }
    json!({ "initial": initial, "steps": steps })
}

#[test]
fn matches_the_typescript_store_on_the_shared_gesture_sequences() {
    let cases = parity::load::<Input, Value>("playback/stillWatching.store.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_same_json(&play(&case.input), &case.expected, &case.name);
    }
}
