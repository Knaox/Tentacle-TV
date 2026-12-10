//! La TENUE À JOUR de la musique gardée — `music/syncPlan.ts`. Elle reçoit ce
//! que l'appareil garde, ce que le serveur dit maintenant, et rend les gestes —
//! jamais un effet.
//!
//! 1. Une playlist gardée a gagné un titre : il est gardé ; elle en a perdu un :
//!    il quitte l'appareil, sauf si quelque chose d'autre le RETIENT.
//! 2. Un titre gardé depuis l'extension a maintenant sa version Jellyfin, ou une
//!    nouvelle identité : la version d'aujourd'hui est gardée, puis — SEULEMENT
//!    une fois complète — l'ancienne copie part. Jamais un titre sans fichier.
//! 3. La forme voulue par le serveur a changé (le mode Allégé), ou le FICHIER
//!    du serveur n'est plus celui de la copie (une meilleure qualité y a été
//!    posée : sa taille exacte a changé — vague 4K, K-6) : la nouvelle copie est
//!    gardée, l'ancienne part une fois la nouvelle complète.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::kept::{KeptMusicCollection, KeptMusicTrack, is_held};
use super::kept_track::kept_to_track;
use super::ordered::Ordered;
use crate::octave::track::{Track, TrackRef};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct WantedForm {
    /// « original » ou « light ».
    pub variant: String,
    pub preset: Option<String>,
    /// La taille EXACTE du fichier du serveur aujourd'hui (l'original) ; absente : pas sue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub expected_size: Option<i64>,
    /// La version de la SOURCE d'un Allégé (`v=` du chemin du plan, serveur de la vague 4L) ; absente : pas dite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub source_version: Option<String>,
}

/// La version de la source qu'un chemin d'Allégé porte (`…&v=<taille>`) ; `None` : un chemin d'avant.
pub fn source_version_of(path: &str) -> Option<&str> {
    let query = path.split_once('?')?.1;
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix("v="))
        .filter(|version| !version.is_empty())
}

impl WantedForm {
    /// Cette copie est-elle la forme voulue, tirée du fichier d'AUJOURD'HUI ? Un original dont la
    /// taille exacte n'est plus celle du serveur est une copie d'hier (le fichier a été remplacé) ; un
    /// Allégé tiré d'une autre version de la source aussi (vague 4L) — une copie d'avant la marque, elle,
    /// tient (aucun retransfert de tout ce qui est gardé à la mise à jour).
    pub fn is_met_by(&self, copy: &KeptMusicTrack) -> bool {
        if copy.variant != self.variant || copy.preset != self.preset {
            return false;
        }
        if self.variant == "light" {
            let kept = copy.source_path.as_deref().and_then(source_version_of);
            return match (self.source_version.as_deref(), kept) {
                (Some(today), Some(kept)) => today == kept,
                _ => true,
            };
        }
        match (self.expected_size, copy.expected_size) {
            (Some(today), Some(kept)) if self.variant == "original" => today == kept,
            _ => true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct SyncActions {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub keep: Vec<TrackRef>,
    pub remove_file_ids: Vec<i64>,
    pub save_collections: Vec<KeptMusicCollection>,
    pub remove_collections: Vec<String>,
}

pub fn hold_key(track_key: &str) -> String {
    format!("track:{track_key}")
}

/// Au plus quelques sauts (`imp:` → `ytm:t:` → `jf:`) : une boucle dans ce
/// qu'on a appris ne bloque rien.
const MAX_HOPS: usize = 4;

/// Le titre d'AUJOURD'HUI de cette clé, en suivant la chaîne des jumeaux ;
/// `None` : elle n'a pas changé.
pub fn current_of<'a>(twins: &'a HashMap<String, TrackRef>, key: &str) -> Option<&'a TrackRef> {
    let mut current: Option<&TrackRef> = None;
    let mut at = key;
    for _ in 0..MAX_HOPS {
        let Some(next) = twins.get(at).filter(|next| next.key() != at && next.key() != key) else {
            break;
        };
        current = Some(next);
        at = next.key();
    }
    current
}

fn unique(keys: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for key in keys {
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out
}

pub struct SyncInputs<'a> {
    pub kept: &'a [KeptMusicTrack],
    pub collections: &'a [KeptMusicCollection],
    /// Le contenu ACTUEL des playlists gardées, par clé de collection ; absente : non relue.
    pub playlists: &'a HashMap<String, Vec<TrackRef>>,
    /// Ce qu'EST aujourd'hui un titre d'ailleurs, par clé `ext:`.
    pub twins: &'a HashMap<String, TrackRef>,
    /// La forme voulue par le serveur pour un titre de la bibliothèque, dans l'ordre donné.
    pub wanted: &'a [(String, WantedForm)],
}

pub fn plan_sync(input: &SyncInputs<'_>, can_keep: impl Fn(&Track) -> bool) -> SyncActions {
    let mut files: Ordered<Vec<&KeptMusicTrack>> = Ordered::default();
    for kept in input.kept.iter().filter(|kept| kept.status != "canceled") {
        match files.get_mut(&kept.track_key) {
            Some(copies) => copies.push(kept),
            None => files.set(&kept.track_key, vec![kept]),
        }
    }
    let mut working: Ordered<KeptMusicCollection> = Ordered::default();
    for collection in input.collections {
        working.set(&collection.key, collection.clone());
    }
    let mut changed: Ordered<()> = Ordered::default();
    let mut remove_collections: Ordered<()> = Ordered::default();
    let mut keep: Ordered<TrackRef> = Ordered::default();
    let mut remove_files: Vec<i64> = Vec::new();
    let mut remove_file = |id: i64| {
        if !remove_files.contains(&id) {
            remove_files.push(id);
        }
    };
    let canonical = |key: &str| current_of(input.twins, key).map_or(key, |twin| twin.key()).to_owned();
    let want_keep = |track: &TrackRef, keep: &mut Ordered<TrackRef>| {
        if !files.contains(track.key()) && can_keep(track) {
            keep.set(track.key(), track.clone());
        }
    };
    let mut candidates: Ordered<()> = Ordered::default();
    let ready = |key: &str| {
        files
            .get(key)
            .is_some_and(|copies| copies.iter().any(|copy| copy.status == "complete"))
    };
    // La copie d'ailleurs que cette collection tient pour `key`, gardée tant que la version d'aujourd'hui n'est pas
    // complète (Damien, 10/12 : la playlist gardée ne montre que les titres dont la copie est là ; passée trop tôt à
    // la clé Jellyfin, le titre y disparaissait). C'est l'étape 2 qui la remplace, une fois la nouvelle complète.
    let shown_key = |key: String, held: &[String]| -> String {
        if ready(&key) {
            return key;
        }
        held.iter()
            .find(|old| {
                **old != key
                    && canonical(old) == key
                    && ready(old)
                    && files
                        .get(old)
                        .and_then(|copies| copies.first())
                        .is_some_and(|copy| copy.origin == "external")
            })
            .cloned()
            .unwrap_or(key)
    };
    // 1. Les playlists relues : leurs titres d'aujourd'hui, à leur clé de bibliothèque si elle existe.
    for key in working.keys() {
        let Some(collection) = working.get_mut(&key) else {
            continue;
        };
        let Some(now) = input.playlists.get(&key).filter(|_| collection.kind == "playlist") else {
            continue;
        };
        let next = unique(
            now.iter()
                .map(|track| shown_key(canonical(track.key()), &collection.track_keys)),
        );
        let today: Vec<String> = next.iter().map(|known| canonical(known)).collect();
        for track in now {
            want_keep(current_of(input.twins, track.key()).unwrap_or(track), &mut keep);
        }
        for old in &collection.track_keys {
            if !today.contains(&canonical(old)) {
                candidates.set(old, ());
            }
        }
        if next != collection.track_keys {
            collection.track_keys = next;
            changed.set(&key, ());
        }
    }
    // 2. Les copies d'ailleurs dont la version d'aujourd'hui existe : gardée d'abord, l'ancienne part une fois la nouvelle complète.
    for (key, copies) in files.iter() {
        let Some(twin) =
            current_of(input.twins, key).filter(|_| copies.first().is_some_and(|copy| copy.origin == "external"))
        else {
            continue;
        };
        if !ready(twin.key()) {
            want_keep(twin, &mut keep);
            continue;
        }
        copies.iter().for_each(|copy| remove_file(copy.file_id));
        for collection_key in working.keys() {
            let Some(collection) = working
                .get_mut(&collection_key)
                .filter(|collection| collection.track_keys.iter().any(|known| known == key))
            else {
                continue;
            };
            collection.track_keys = unique(collection.track_keys.iter().map(|known| {
                if known == key {
                    twin.key().to_owned()
                } else {
                    known.clone()
                }
            }));
            changed.set(&collection_key, ());
        }
        if let Some(hold) = working.delete(&hold_key(key)) {
            remove_collections.set(&hold.key, ());
            changed.delete(&hold.key);
            let moved = KeptMusicCollection {
                key: hold_key(twin.key()),
                track_keys: vec![twin.key().to_owned()],
                ..hold
            };
            changed.set(&moved.key, ());
            working.set(&moved.key.clone(), moved);
        }
    }
    // 3. La forme voulue par le serveur a changé : la nouvelle d'abord, l'ancienne ensuite.
    for (key, form) in input.wanted {
        let Some(copies) = files.get(key) else {
            continue;
        };
        // La copie d'aujourd'hui déjà complète d'abord : c'est elle qui libère les autres.
        let met = copies.iter().filter(|copy| form.is_met_by(copy));
        match met
            .clone()
            .find(|copy| copy.status == "complete")
            .or_else(|| met.clone().next())
        {
            None => {
                if let Some(first) = copies.first() {
                    let track = kept_to_track(first, None);
                    if can_keep(&track) {
                        keep.set(key, TrackRef::new(track));
                    }
                }
            }
            Some(matching) if matching.status == "complete" => copies
                .iter()
                .filter(|copy| copy.file_id != matching.file_id)
                .for_each(|copy| remove_file(copy.file_id)),
            Some(_) => {}
        }
    }
    // 4. Les titres que leur playlist a perdus, et que plus rien ne retient : ils quittent l'appareil.
    for key in candidates.keys() {
        if is_held(&key, working.values(), None) {
            continue;
        }
        files
            .get(&key)
            .into_iter()
            .flatten()
            .for_each(|copy| remove_file(copy.file_id));
        keep.delete(&key);
    }
    SyncActions {
        keep: keep.values().cloned().collect(),
        remove_file_ids: remove_files,
        save_collections: changed
            .keys()
            .iter()
            .filter_map(|key| working.get(key).cloned())
            .collect(),
        remove_collections: remove_collections.keys(),
    }
}
