//! « Titres récemment recherchés » de l'appareil (`useSearchPickRecorder` → `rememberTrack`, `forgetTrack`,
//! « Tout effacer ») : la règle pure, puis la porte (`searchHistory` › `device`) sur le stockage de l'hôte.

use serde_json::{Value, json};

use super::search_history_device::{RECENT_SEARCH_TRACKS_KEY, TrackGesture, device_tracks_after};
use crate::host::testing::TestHost;

fn track(key: &str) -> Value {
    json!({ "key": key, "title": format!("Titre {key}"), "artists": [{ "name": "Artiste" }] })
}

fn keys(raw: &str) -> Vec<String> {
    serde_json::from_str::<Vec<Value>>(raw)
        .unwrap_or_default()
        .iter()
        .filter_map(|entry| entry["track"]["key"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn un_titre_lance_passe_en_tete_une_seule_fois() {
    let first = device_tracks_after(None, TrackGesture::Pick(&track("a")), 1_000.0).expect("écrit");
    let raw = serde_json::to_string(&first).unwrap();
    let second = device_tracks_after(Some(&raw), TrackGesture::Pick(&track("b")), 2_000.0).expect("écrit");
    let raw = serde_json::to_string(&second).unwrap();
    let again = device_tracks_after(Some(&raw), TrackGesture::Pick(&track("a")), 3_000.0).expect("écrit");
    assert_eq!(keys(&serde_json::to_string(&again).unwrap()), ["a", "b"]);
}

#[test]
fn oublier_un_titre_et_refuser_un_instantane_mal_forme() {
    let raw = serde_json::to_string(&device_tracks_after(None, TrackGesture::Pick(&track("a")), 1.0).unwrap()).unwrap();
    let forgot = device_tracks_after(Some(&raw), TrackGesture::Forget("a"), 2.0).expect("écrit");
    assert!(forgot.is_empty());
    assert!(device_tracks_after(None, TrackGesture::Pick(&json!({ "key": "x" })), 1.0).is_none());
}

#[test]
fn la_porte_note_oublie_et_efface_sur_l_appareil() {
    let host = TestHost::new();
    let device = |extra: Value| {
        let mut intent = json!({ "domain": "octave", "type": "searchHistory", "op": "device", "now": 5_000.0 });
        if let (Some(intent), Some(extra)) = (intent.as_object_mut(), extra.as_object()) {
            intent.extend(extra.clone());
        }
        host.ask(intent)["data"].clone()
    };
    let told = device(json!({ "pickTrack": track("a") }));
    assert_eq!(told["recentTracks"][0]["track"]["key"], "a");
    device(json!({ "pickTrack": track("b") }));
    let stored = host
        .platform
        .item(RECENT_SEARCH_TRACKS_KEY)
        .expect("écrit sur l'appareil");
    assert_eq!(keys(&stored), ["b", "a"]);
    let told = device(json!({ "forgetTrack": "b" }));
    assert_eq!(told["recentTracks"].as_array().map(Vec::len), Some(1));
    device(json!({ "push": "daft punk" }));
    let told = device(json!({ "clear": true }));
    assert_eq!(told["recentTracks"], json!([]));
    assert_eq!(told["recentQueries"], json!([]));
}

#[test]
fn le_miroir_du_compte_s_ecrit_sur_l_appareil_et_le_versement_n_a_lieu_qu_une_fois() {
    let host = TestHost::new();
    let device = |extra: Value| {
        let mut intent = json!({ "domain": "octave", "type": "searchHistory", "op": "device", "now": 9_000.0 });
        if let (Some(intent), Some(extra)) = (intent.as_object_mut(), extra.as_object()) {
            intent.extend(extra.clone());
        }
        host.ask(intent)["data"].clone()
    };
    assert_eq!(
        device(json!({}))["synced"],
        Value::Null,
        "sans la demande : la forme d'avant"
    );
    assert_eq!(device(json!({ "markSynced": false }))["synced"], json!(false));
    let mirror = json!({ "queries": [{ "text": "daft punk", "at": 5 }], "tracks": [{ "track": track("a"), "at": 4 }] });
    let told = device(json!({ "mirror": mirror, "markSynced": true }));
    assert_eq!(told["synced"], json!(true));
    assert_eq!(told["recentQueries"], json!(["daft punk"]));
    assert_eq!(told["recentTracks"][0]["track"]["key"], "a");
    assert_eq!(
        host.platform.item("tentacle_octave_search_history_synced").as_deref(),
        Some("true")
    );
}
