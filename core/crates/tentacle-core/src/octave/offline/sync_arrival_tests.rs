//! Damien, 10/12 (bureau 1.50.0, mobile 1.40.0) : un titre hors bibliothèque ajouté à une playlist GARDÉE se joue
//! et se garde depuis l'extension ; dès que l'extension le fait entrer dans Jellyfin, il DISPARAISSAIT de la playlist
//! gardée. La playlist relue cite l'élément Jellyfin : la collection passait aussitôt à sa clé, que l'appareil n'a
//! pas encore (la playlist gardée ne montre que les titres dont la copie est complète). La copie d'ailleurs reste à
//! SA place jusqu'à ce que la version Jellyfin soit complète — `syncPlan.test.ts`, même règle.

use std::collections::HashMap;

use serde_json::json;

use super::kept::{KeptMusicCollection, KeptMusicTrack};
use super::sync_plan::{SyncActions, SyncInputs, plan_sync};
use crate::octave::track::TrackRef;

const PL: &str = "playlist:jf:p1";
const EXT: &str = "ext:musique:ytm:t:x";

fn track(key: &str) -> TrackRef {
    let library = key.strip_prefix("jf:");
    serde_json::from_value(json!({
        "key": key,
        "jellyfinId": library,
        "title": key,
        "availability": if library.is_some() { "library" } else { "remote" },
    }))
    .expect("titre")
}

fn copy(file_id: i64, key: &str, status: &str) -> KeptMusicTrack {
    KeptMusicTrack {
        file_id,
        item_id: key.to_owned(),
        track_key: key.to_owned(),
        origin: if key.starts_with("jf:") { "library" } else { "external" }.to_owned(),
        variant: "original".to_owned(),
        status: status.to_owned(),
        title: key.to_owned(),
        track_json: json!({ "key": key, "title": key }).to_string(),
        ..KeptMusicTrack::default()
    }
}

fn playlist(keys: &[&str]) -> KeptMusicCollection {
    KeptMusicCollection {
        key: PL.to_owned(),
        kind: "playlist".to_owned(),
        title: "Route".to_owned(),
        subtitle: None,
        cover_item_id: None,
        track_keys: keys.iter().map(|key| (*key).to_owned()).collect(),
        updated_at: 0,
    }
}

fn plan(kept: &[KeptMusicTrack], held: &[&str], now: &[&str]) -> SyncActions {
    plan_with(kept, held, now, HashMap::from([(EXT.to_owned(), track("jf:z"))]))
}

fn plan_with(kept: &[KeptMusicTrack], held: &[&str], now: &[&str], twins: HashMap<String, TrackRef>) -> SyncActions {
    let collections = vec![playlist(held)];
    let playlists = HashMap::from([(PL.to_owned(), now.iter().map(|key| track(key)).collect())]);
    let input = SyncInputs {
        kept,
        collections: &collections,
        playlists: &playlists,
        twins: &twins,
        wanted: &[],
    };
    plan_sync(&input, |_| true)
}

fn keys(actions: &SyncActions) -> Vec<(String, Vec<String>)> {
    actions
        .save_collections
        .iter()
        .map(|collection| (collection.key.clone(), collection.track_keys.clone()))
        .collect()
}

#[test]
fn la_version_jellyfin_pas_encore_la_garde_la_copie_d_ailleurs_a_sa_place() {
    let kept = [
        copy(1, "jf:a", "complete"),
        copy(2, EXT, "complete"),
        copy(3, "jf:b", "complete"),
    ];
    let actions = plan(&kept, &["jf:a", EXT, "jf:b"], &["jf:a", "jf:z", "jf:b"]);
    let wanted: Vec<&str> = actions.keep.iter().map(|track| track.key()).collect();
    assert_eq!(wanted, ["jf:z"], "la version Jellyfin se garde");
    assert!(actions.remove_file_ids.is_empty(), "la copie d'ailleurs reste");
    assert!(
        actions.save_collections.is_empty(),
        "la playlist gardée garde le titre : {:?}",
        keys(&actions)
    );
}

#[test]
fn la_version_jellyfin_en_route_rien_ne_bouge() {
    let kept = [
        copy(1, "jf:a", "complete"),
        copy(2, EXT, "complete"),
        copy(4, "jf:z", "downloading"),
        copy(3, "jf:b", "complete"),
    ];
    let actions = plan(&kept, &["jf:a", EXT, "jf:b"], &["jf:a", "jf:z", "jf:b"]);
    assert!(actions.keep.is_empty() && actions.remove_file_ids.is_empty());
    assert!(actions.save_collections.is_empty(), "{:?}", keys(&actions));
}

#[test]
fn la_version_jellyfin_complete_prend_la_place_et_la_copie_d_ailleurs_part() {
    let kept = [
        copy(1, "jf:a", "complete"),
        copy(2, EXT, "complete"),
        copy(4, "jf:z", "complete"),
        copy(3, "jf:b", "complete"),
    ];
    let actions = plan(&kept, &["jf:a", EXT, "jf:b"], &["jf:a", "jf:z", "jf:b"]);
    assert_eq!(actions.remove_file_ids, [2]);
    assert_eq!(
        keys(&actions),
        [(
            PL.to_owned(),
            vec!["jf:a".to_owned(), "jf:z".to_owned(), "jf:b".to_owned()]
        )]
    );
}

#[test]
fn le_titre_vraiment_retire_de_la_playlist_part_toujours() {
    let kept = [copy(1, "jf:a", "complete"), copy(2, EXT, "complete")];
    let actions = plan(&kept, &["jf:a", EXT], &["jf:a"]);
    assert_eq!(actions.remove_file_ids, [2]);
}

/// Une playlist IMPORTÉE : l'entrée gardée sous sa fiche d'hier (`imp:`) a changé d'identité chez l'extension, puis
/// est entrée dans Jellyfin — la chaîne est suivie, la copie reste à sa place jusqu'à la version Jellyfin complète.
#[test]
fn une_playlist_importee_garde_la_copie_d_hier_jusqu_a_la_version_jellyfin() {
    const IMP: &str = "ext:musique:imp:r";
    let chain = || HashMap::from([(IMP.to_owned(), track(EXT)), (EXT.to_owned(), track("jf:z"))]);
    let kept = [
        copy(1, "jf:a", "complete"),
        copy(2, IMP, "complete"),
        copy(3, "jf:b", "complete"),
    ];
    let actions = plan_with(&kept, &["jf:a", IMP, "jf:b"], &["jf:a", "jf:z", "jf:b"], chain());
    assert!(actions.remove_file_ids.is_empty());
    assert!(actions.save_collections.is_empty(), "{:?}", keys(&actions));

    let kept = [
        copy(1, "jf:a", "complete"),
        copy(2, IMP, "complete"),
        copy(4, "jf:z", "complete"),
        copy(3, "jf:b", "complete"),
    ];
    let actions = plan_with(&kept, &["jf:a", IMP, "jf:b"], &["jf:a", "jf:z", "jf:b"], chain());
    assert_eq!(actions.remove_file_ids, [2]);
    assert_eq!(
        keys(&actions),
        [(
            PL.to_owned(),
            vec!["jf:a".to_owned(), "jf:z".to_owned(), "jf:b".to_owned()]
        )]
    );
}
