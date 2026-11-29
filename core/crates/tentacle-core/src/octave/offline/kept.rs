//! La musique GARDÉE sur l'appareil et où elle en est — les formes de
//! `core/musicLibrary.ts` et les règles de `music/keptProgress.ts`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::js;

/// Un titre gardé, tel que la page le consomme (`KeptMusicTrack`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct KeptMusicTrack {
    pub file_id: i64,
    pub item_id: String,
    pub track_key: String,
    /// « library » ou « external ».
    pub origin: String,
    /// « original » ou « light ».
    pub variant: String,
    /// Le palier de l'Allégé audio, `null` pour l'original.
    pub preset: Option<String>,
    /// « queued », « downloading », « paused », « complete », « error », « canceled ».
    pub status: String,
    pub error_code: Option<String>,
    pub paused_by_user: bool,
    pub bytes_done: i64,
    pub expected_size: Option<i64>,
    /// Le serveur le prépare encore (aucun octet n'est parti).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preparing: Option<bool>,
    /// L'heure de la prochaine relance (le serveur l'a dite : `Retry-After`).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number | null")]
    pub retry_at: Option<f64>,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_key: Option<String>,
    pub disc_number: Option<i64>,
    pub track_number: Option<i64>,
    pub duration_ms: Option<i64>,
    /// La pochette sur le disque, `null` tant qu'elle n'y est pas.
    pub cover_rel: Option<String>,
    /// Le chemin du serveur d'où le titre a été tiré : le repli de la lecture.
    pub source_path: Option<String>,
    pub track_json: String,
    pub created_at: i64,
}

/// Ce qui RETIENT des titres sur l'appareil : un album ou une playlist gardés
/// en entier, ou « track » — un titre gardé seul.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct KeptMusicCollection {
    pub key: String,
    /// « album », « playlist » ou « track ».
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub cover_item_id: Option<String>,
    pub track_keys: Vec<String>,
    pub updated_at: i64,
}

/// Un titre seul : « none », « progress », « complete » ou « failed ».
pub fn track_phase(kept: Option<&KeptMusicTrack>) -> &'static str {
    match kept.map(|kept| kept.status.as_str()) {
        None | Some("canceled") => "none",
        Some("complete") => "complete",
        Some("error") => "failed",
        Some(_) => "progress",
    }
}

/// Ce que la marque d'un titre en cours dit : « waiting » en file ;
/// « preparing » le serveur le prépare ; « transferring » ses octets arrivent.
pub fn track_stage(kept: Option<&KeptMusicTrack>) -> &'static str {
    let phase = track_phase(kept);
    let Some(kept) = kept.filter(|_| phase == "progress") else {
        return phase;
    };
    let live = kept.status == "downloading" || (kept.status == "paused" && !kept.paused_by_user);
    if kept.preparing == Some(true) && live {
        "preparing"
    } else if kept.status == "downloading" {
        "transferring"
    } else {
        "waiting"
    }
}

pub fn track_fraction(kept: &KeptMusicTrack) -> f64 {
    if kept.status == "complete" {
        return 1.0;
    }
    match kept.expected_size {
        Some(size) if size > 0 => (kept.bytes_done as f64 / size as f64).min(1.0),
        _ => 0.0,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptSummary {
    /// « none », « progress », « complete » ou « failed ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub phase: crate::wire::FixedStr,
    /// Titres gardés en entier, sur `total` titres demandés.
    pub done: usize,
    pub total: usize,
    /// 0..1, d'après les octets quand on les connaît, sinon les titres.
    #[ts(type = "number")]
    pub fraction: Value,
}

/// Les copies par clé de titre (`byKey` du magasin).
pub type KeptByKey<'a> = HashMap<&'a str, &'a KeptMusicTrack>;

pub fn by_key(tracks: &[KeptMusicTrack]) -> KeptByKey<'_> {
    tracks.iter().map(|kept| (kept.track_key.as_str(), kept)).collect()
}

/// Une collection (les clés de ses titres) : rien gardé → « none » ; un
/// transfert en cours → « progress » ; tout complet → « complete » ; plus rien
/// en cours mais un titre en défaut → « failed ». `whole_kept` : elle a été
/// gardée EN ENTIER ; sinon, s'il lui manque des titres, « none ».
pub fn collection_summary(keys: &[String], by_key: &KeptByKey<'_>, whole_kept: bool) -> KeptSummary {
    let kept: Vec<&KeptMusicTrack> = keys
        .iter()
        .filter_map(|key| by_key.get(key.as_str()).copied())
        .filter(|kept| kept.status != "canceled")
        .collect();
    if kept.is_empty() || (!whole_kept && kept.len() < keys.len()) {
        return KeptSummary {
            phase: "none",
            done: 0,
            total: 0,
            fraction: Value::from(0),
        };
    }
    let done = kept.iter().filter(|kept| kept.status == "complete").count();
    let running = kept.iter().any(|kept| track_phase(Some(kept)) == "progress");
    let failed = kept.iter().any(|kept| kept.status == "error");
    let fraction = kept.iter().fold(0.0, |sum, kept| sum + track_fraction(kept)) / kept.len() as f64;
    let phase = if running {
        "progress"
    } else if failed {
        "failed"
    } else if done == kept.len() {
        "complete"
    } else {
        "progress"
    };
    KeptSummary {
        phase,
        done,
        total: kept.len(),
        fraction: js::number(fraction),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptStages {
    pub waiting: usize,
    pub preparing: usize,
    pub transferring: usize,
}

/// Où en est un lot : combien de ses titres attendent, se préparent, arrivent.
pub fn collection_stages(keys: &[String], by_key: &KeptByKey<'_>) -> KeptStages {
    let mut out = KeptStages::default();
    for key in keys {
        match track_stage(by_key.get(key.as_str()).copied()) {
            "waiting" => out.waiting += 1,
            "preparing" => out.preparing += 1,
            "transferring" => out.transferring += 1,
            _ => {}
        }
    }
    out
}

/// La place occupée par ce que le compte a gardé (octets sur le disque).
pub fn kept_bytes(tracks: &[KeptMusicTrack]) -> i64 {
    tracks.iter().map(|kept| kept.bytes_done).sum()
}

/// Des titres PARTENT en ce moment (en file, en cours, en pause du système).
pub fn kept_transfers_running(tracks: &[KeptMusicTrack]) -> bool {
    tracks.iter().any(|kept| {
        matches!(kept.status.as_str(), "queued" | "downloading") || (kept.status == "paused" && !kept.paused_by_user)
    })
}

/// Ce qui retient encore ce titre, hors la collection `except`.
pub fn is_held<'a>(
    track_key: &str,
    collections: impl IntoIterator<Item = &'a KeptMusicCollection>,
    except: Option<&str>,
) -> bool {
    collections.into_iter().any(|collection| {
        Some(collection.key.as_str()) != except && collection.track_keys.iter().any(|key| key == track_key)
    })
}

/// Ce que retirer la collection `whole_key` emporte de l'appareil : les copies
/// de ses titres que rien d'autre ne retient, chacune une fois.
pub fn own_copies<'a>(
    keys: &[String],
    by_key: &KeptByKey<'a>,
    collections: &[KeptMusicCollection],
    whole_key: &str,
) -> Vec<&'a KeptMusicTrack> {
    let mut out: Vec<&KeptMusicTrack> = Vec::new();
    for key in keys {
        let Some(copy) = by_key.get(key.as_str()).copied() else {
            continue;
        };
        if is_held(key, collections, Some(whole_key)) || is_held(&copy.track_key, collections, Some(whole_key)) {
            continue;
        }
        // `Map.set` : une copie déjà citée garde sa place.
        if !out.iter().any(|known| known.file_id == copy.file_id) {
            out.push(copy);
        }
    }
    out
}
