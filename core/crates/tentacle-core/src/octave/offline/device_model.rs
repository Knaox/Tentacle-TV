//! « Sur cet appareil » — `music/deviceModel.ts` et la place prise
//! (`keptStorage.ts`) : les titres gardés relus de leur fiche (sans réseau),
//! leur pochette LOCALE quand elle est sur le disque, et les albums et
//! playlists gardés en entier, dans leur ordre. Une règle PURE.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::kept::{KeptMusicCollection, KeptMusicTrack};
use super::kept_track::kept_to_track;
use crate::octave::track::Track;

/// Un album ou une playlist gardés, montrés.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct DeviceCollection {
    pub key: String,
    /// « album » ou « playlist ».
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub artwork_url: Option<String>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Track>,
    /// La clé de chaque titre DANS la collection (celle d'aujourd'hui), parallèle à `tracks`.
    pub keys: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct DeviceModel {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Track>,
    pub collections: Vec<DeviceCollection>,
}

/// L'adresse locale d'une pochette gardée : `prefix` + chemin relatif ; sans préfixe, aucune.
pub fn local_url(prefix: Option<&str>, rel: &str) -> Option<String> {
    prefix
        .filter(|prefix| !prefix.is_empty())
        .map(|prefix| format!("{prefix}{rel}"))
}

/// `deviceModel` : `aliases` mène une clé montrée aujourd'hui à la clé de sa copie (renommages,
/// `keptMusicStore` → `byKey`) ; absente, la clé de la copie.
pub fn device_model(
    kept: &[KeptMusicTrack],
    collections: &[KeptMusicCollection],
    cover_prefix: Option<&str>,
    complete_only: bool,
    aliases: &HashMap<String, String>,
) -> DeviceModel {
    let visible = |copy: &KeptMusicTrack| {
        if complete_only {
            copy.status == "complete"
        } else {
            copy.status != "canceled"
        }
    };
    let track_of = |copy: &KeptMusicTrack| {
        let local = copy.cover_rel.as_deref().and_then(|rel| local_url(cover_prefix, rel));
        kept_to_track(copy, local.as_deref())
    };
    // `new Map(shown.map(…))` : la dernière copie d'une clé l'emporte, à la place de la première.
    let mut by_key: Vec<(&str, &KeptMusicTrack)> = Vec::new();
    for copy in kept.iter().filter(|copy| visible(copy)) {
        match by_key.iter_mut().find(|(key, _)| *key == copy.track_key) {
            Some(slot) => slot.1 = copy,
            None => by_key.push((&copy.track_key, copy)),
        }
    }
    let find = |key: &str| by_key.iter().find(|(known, _)| *known == key).map(|(_, copy)| *copy);
    let copy_of = |key: &str| {
        let resolved = aliases
            .get(key)
            .and_then(|alias| kept.iter().find(|copy| &copy.track_key == alias));
        resolved.filter(|copy| visible(copy)).or_else(|| find(key))
    };
    let mut out = Vec::new();
    for collection in collections {
        // Un titre gardé seul n'est pas une collection à montrer : il ne fait que le retenir.
        if collection.kind == "track" {
            continue;
        }
        let found: Vec<(String, Track)> = collection
            .track_keys
            .iter()
            .filter_map(|key| copy_of(key).map(|copy| (key.clone(), track_of(copy))))
            .collect();
        if found.is_empty() {
            continue;
        }
        let artwork_url = found.iter().find_map(|(_, track)| {
            track
                .text("artworkUrl")
                .filter(|url| !url.is_empty())
                .map(str::to_owned)
        });
        let (keys, tracks) = found.into_iter().unzip();
        out.push(DeviceCollection {
            key: collection.key.clone(),
            kind: collection.kind.clone(),
            title: collection.title.clone(),
            subtitle: collection.subtitle.clone(),
            artwork_url,
            tracks,
            keys,
        });
    }
    DeviceModel {
        tracks: by_key.iter().map(|(_, copy)| track_of(copy)).collect(),
        collections: out,
    }
}

/// Les copies de ces clés (chacune une fois), hors annulées.
fn copies_of<'a>(keys: &[String], kept: &'a [KeptMusicTrack]) -> Vec<&'a KeptMusicTrack> {
    let mut out: Vec<&KeptMusicTrack> = Vec::new();
    for key in keys {
        // `byKey` : la DERNIÈRE copie d'une clé.
        let copy = kept.iter().rev().find(|copy| &copy.track_key == key);
        if let Some(copy) = copy.filter(|copy| copy.status != "canceled") {
            match out.iter().position(|known| known.file_id == copy.file_id) {
                Some(index) => out[index] = copy,
                None => out.push(copy),
            }
        }
    }
    out
}

/// `bytesOnDisk` : la place que prennent ces copies.
pub fn bytes_on_disk<'a>(copies: impl IntoIterator<Item = &'a KeptMusicTrack>) -> i64 {
    copies
        .into_iter()
        .map(|copy| {
            if copy.status == "canceled" {
                0
            } else {
                copy.bytes_done.max(0)
            }
        })
        .sum()
}

/// `collectionBytes` : la place d'un album ou d'une playlist (les clés de ses titres).
pub fn collection_bytes(keys: &[String], kept: &[KeptMusicTrack]) -> i64 {
    bytes_on_disk(copies_of(keys, kept))
}
