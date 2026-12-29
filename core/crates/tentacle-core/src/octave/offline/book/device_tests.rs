//! « Sur cet appareil » : la jaquette d'une collection, un titre renommé, la porte du droit.

use serde_json::json;

use super::*;
use crate::octave::offline::kept::KeptMusicCollection;

const PLAYLIST_KEY: &str = "playlist:jf:p";

fn copy(file_id: i64, key: &str, album: &str, cover: bool) -> KeptMusicTrack {
    let library = key.starts_with("jf:");
    let track = json!({ "key": key, "title": key, "jellyfinId": library.then(|| key.to_owned()), "artists": [{ "name": album }],
        "album": { "title": album }, "artworkUrl": format!("/api/music/artwork/{album}"), "durationMs": 1_000 });
    KeptMusicTrack {
        file_id,
        track_key: key.to_owned(),
        origin: if library { "library" } else { "external" }.to_owned(),
        status: "complete".to_owned(),
        cover_rel: cover.then(|| format!("{file_id}.jpg")),
        track_json: track.to_string(),
        ..KeptMusicTrack::default()
    }
}

fn book(tracks: Vec<KeptMusicTrack>, keys: &[&str]) -> KeptBook {
    let covers = tracks.iter().filter_map(|copy| copy.cover_rel.clone());
    let mut book = KeptBook {
        covers: covers.map(|rel| (rel.clone(), format!("file:///{rel}"))).collect(),
        collections: vec![KeptMusicCollection {
            key: PLAYLIST_KEY.to_owned(),
            kind: "playlist".to_owned(),
            title: "Route".to_owned(),
            subtitle: None,
            cover_item_id: None,
            track_keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            updated_at: 0,
        }],
        surface: MusicOfflineSurface {
            visible: true,
            library: true,
            external_from: None,
        },
        tracks,
        ..KeptBook::default()
    };
    book.reindex();
    book
}

use crate::octave::offline::rules::MusicOfflineSurface;

#[test]
fn without_network_only_the_covers_on_disk_count() {
    let tracks = (1..=4)
        .map(|n| copy(n, &format!("jf:{n}"), &format!("a{n}"), n != 4))
        .collect();
    let book = book(tracks, &["jf:1", "jf:2", "jf:3", "jf:4"]);
    let model = model(&book, true);
    let here = covers(&book, &model.collections[0], false, 0);
    assert!(here.iter().all(|url| url.starts_with("file:///")), "{here:?}");
    let online = covers(&book, &model.collections[0], true, 0);
    assert_eq!(online.len(), 4, "en ligne, la quatrième vient du serveur : {online:?}");
}

#[test]
fn a_renamed_track_keeps_its_place() {
    let mut book = book(
        vec![copy(1, "jf:1", "a", true), copy(2, "ext:x:old", "b", true)],
        &["ext:x:new", "jf:1"],
    );
    book.formers = vec![("ext:x:new".to_owned(), vec!["ext:x:old".to_owned()])];
    book.reindex();
    let model = model(&book, true);
    let keys: Vec<&str> = model.collections[0].tracks.iter().map(Track::key).collect();
    assert_eq!(keys, ["ext:x:old", "jf:1"]);
    assert!(book.complete("ext:x:new"), "et se reconnaît sous sa clé d'aujourd'hui");
}

#[test]
fn without_the_right_nothing_kept_is_shown() {
    let mut book = book(vec![copy(1, "jf:1", "a", true)], &["jf:1"]);
    book.surface = MusicOfflineSurface::default();
    let model = model(&book, false);
    assert!(model.tracks.is_empty() && model.collections.is_empty());
}
