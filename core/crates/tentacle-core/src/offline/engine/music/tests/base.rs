//! La mise en file et la bibliothèque de la musique dans la base du moteur —
//! les cas de `musicKeep.test.ts` (offline-core), sans le transfert.

use rusqlite::Connection;

use crate::offline::engine::enqueue::EnqueueError;
use crate::offline::engine::listing::list_for_user;
use crate::offline::engine::music::keep::{OfflineMusicKeepItem, enqueue_music_batch, music_rel_path};
use crate::offline::engine::music::keys::music_item_id;
use crate::offline::engine::music::library::{
    OfflineMusicCollectionInput, delete_music_collection, is_music_item, list_music_collections, list_music_for_user,
    music_item_of_key, save_music_collection,
};
use crate::offline::engine::music::version::SourceVersion;
use crate::offline::engine::paths::CAPACITY_MARGIN_BYTES;
use crate::offline::engine::queue::get_file;
use crate::offline::engine::store::delete_claim;
use crate::offline::engine::testing::{database, memory_volume};

const GIB: i64 = 1024 * 1024 * 1024;
pub(crate) const JF: &str = "0123456789abcdef0123456789abcdef";

pub(crate) fn track() -> OfflineMusicKeepItem {
    OfflineMusicKeepItem {
        track_key: format!("jf:{JF}"),
        origin: "library".to_owned(),
        source_path: format!("/api/downloads/original/{JF}?mediaSourceId={JF}"),
        variant: "original".to_owned(),
        preset: None,
        container_ext: "flac".to_owned(),
        expected_size: Some(3),
        estimated_size: None,
        title: "Atlantean Twilight".to_owned(),
        artist: Some("Elegant Piano".to_owned()),
        album: Some("Piano".to_owned()),
        album_key: Some("jf:album1".to_owned()),
        disc_number: Some(1),
        track_number: Some(2),
        duration_ms: Some(20_000),
        artwork_path: Some(format!("/api/music/artwork/{JF}")),
        track_json: format!(r#"{{"key":"jf:{JF}","title":"Atlantean Twilight"}}"#),
    }
}

pub(crate) fn external() -> OfflineMusicKeepItem {
    OfflineMusicKeepItem {
        track_key: "ext:sillon:ytm:t:dQw4w9WgXcQ".to_owned(),
        origin: "external".to_owned(),
        source_path: "/api/plugins/sillon/music/offline/ytm%3At%3AdQw4w9WgXcQ".to_owned(),
        container_ext: "audio".to_owned(),
        expected_size: None,
        estimated_size: Some(5_000_000),
        artwork_path: None,
        ..track()
    }
}

fn keep(db: &Connection, user: &str, items: Vec<OfflineMusicKeepItem>, free: i64) -> Result<Vec<i64>, &'static str> {
    let outcome =
        enqueue_music_batch(db, user, items, free, 1_000, CAPACITY_MARGIN_BYTES, None).map_err(|error| error.code())?;
    Ok(outcome.file_ids)
}

#[test]
fn names_the_media_after_the_variant() {
    assert_eq!(
        music_rel_path(JF, &track(), SourceVersion(None)),
        format!("media/{JF}/audio-original.flac")
    );
    let light = OfflineMusicKeepItem {
        variant: "light".to_owned(),
        preset: Some("a256".to_owned()),
        ..track()
    };
    assert_eq!(
        music_rel_path(JF, &light, SourceVersion(None)),
        format!("media/{JF}/audio-a256.m4a")
    );
}

#[test]
fn refuses_a_batch_whose_source_is_not_on_the_server() {
    let db = database();
    let elsewhere = OfflineMusicKeepItem {
        source_path: "https://ailleurs.exemple/a.flac".to_owned(),
        ..track()
    };
    let wrong_origin = OfflineMusicKeepItem {
        origin: "external".to_owned(),
        ..track()
    };
    assert_eq!(keep(&db, "u", vec![elsewhere], 100 * GIB), Err("invalid-item"));
    assert_eq!(keep(&db, "u", vec![wrong_origin], 100 * GIB), Err("invalid-item"));
    assert_eq!(keep(&db, "u", Vec::new(), 100 * GIB), Err("empty-batch"));
    assert!(matches!(
        enqueue_music_batch(&db, "u", Vec::new(), GIB, 1, 0, None),
        Err(EnqueueError::EmptyBatch)
    ));
}

#[test]
fn an_artwork_that_cannot_be_kept_leaves_alone_and_the_track_stays() {
    let db = database();
    let library = OfflineMusicKeepItem {
        artwork_path: Some("https://ailleurs.exemple/a.jpg".to_owned()),
        ..track()
    };
    let elsewhere = OfflineMusicKeepItem {
        artwork_path: Some("https://ailleurs.exemple/a.jpg?api_key=x".to_owned()),
        ..external()
    };
    assert!(keep(&db, "u", vec![library], 100 * GIB).is_ok());
    assert!(keep(&db, "u", vec![elsewhere], 100 * GIB).is_ok());
    let mut statement = db.prepare("SELECT artwork_path FROM music_meta").expect("la requête");
    let paths: Vec<Option<String>> = statement
        .query_map([], |row| row.get(0))
        .expect("les lignes")
        .collect::<Result<_, _>>()
        .expect("lues");
    assert_eq!(paths, [None, None]);
}

#[test]
fn refuses_the_whole_album_for_lack_of_space_never_half() {
    let db = database();
    let big = OfflineMusicKeepItem {
        expected_size: Some(GIB),
        ..track()
    };
    let outcome =
        enqueue_music_batch(&db, "u", vec![big, external()], GIB, 1, CAPACITY_MARGIN_BYTES, None).expect("répond");
    assert!(!outcome.accepted);
    assert_eq!(outcome.needed_bytes, GIB + 5_000_000);
    assert_eq!(list_music_for_user(&db, "u").expect("liste"), []);
    let rows: i64 = db
        .query_row("SELECT COUNT(*) FROM music_meta", [], |row| row.get(0))
        .expect("compté");
    assert_eq!(rows, 0, "rien n'est écrit");
}

#[test]
fn keeps_the_track_in_the_film_engine_without_showing_in_their_list() {
    let db = database();
    let ids = keep(&db, "u", vec![track(), external()], 100 * GIB).expect("accepté");
    let kept = list_music_for_user(&db, "u").expect("liste");
    let keys: Vec<&str> = kept.iter().map(|kept| kept.track.track_key.as_str()).collect();
    assert_eq!(keys, [format!("jf:{JF}").as_str(), "ext:sillon:ytm:t:dQw4w9WgXcQ"]);
    let first = &kept[0].track;
    assert_eq!(kept[0].rel_path, format!("media/{JF}/audio-original.flac"));
    assert_eq!(
        (
            first.status.as_str(),
            first.origin.as_str(),
            first.title.as_str(),
            first.track_number
        ),
        ("queued", "library", "Atlantean Twilight", Some(2))
    );
    assert_eq!((first.preparing, first.retry_at), (Some(false), None));
    assert_eq!(list_for_user(&db, "u").expect("films"), []);
    assert_eq!(list_music_for_user(&db, "autre").expect("liste"), []);
    assert!(is_music_item(&db, JF).expect("lu"));
    let external_id = music_item_id(&external().track_key);
    assert_eq!(music_item_of_key(&db, &external().track_key).expect("lu"), external_id);
    let file = get_file(&db, ids[1]).expect("lu").expect("le fichier");
    assert_eq!(file.source_path.as_deref(), Some(external().source_path.as_str()));
    assert_eq!(
        file.expected_size, None,
        "l'original d'ailleurs n'a pas de taille exacte"
    );
}

#[test]
fn two_accounts_share_a_file_and_the_last_one_takes_the_record_with_it() {
    let db = database();
    let (_, volume) = memory_volume();
    let first = keep(&db, "u", vec![track()], 100 * GIB).expect("accepté")[0];
    let second = keep(&db, "v", vec![track()], 100 * GIB).expect("accepté")[0];
    assert_eq!(second, first);
    delete_claim(&db, &volume, "u", first).expect("retiré");
    assert!(is_music_item(&db, JF).expect("lu"));
    delete_claim(&db, &volume, "v", first).expect("retiré");
    assert!(!is_music_item(&db, JF).expect("lu"));
}

#[test]
fn the_list_is_sorted_by_album_disc_track_then_title() {
    let db = database();
    let at =
        |key: &str, album: Option<&str>, disc: Option<i64>, number: Option<i64>, title: &str| OfflineMusicKeepItem {
            track_key: format!("ext:test:{key}"),
            origin: "external".to_owned(),
            album: album.map(str::to_owned),
            disc_number: disc,
            track_number: number,
            title: title.to_owned(),
            ..external()
        };
    let batch = vec![
        at("e", Some("B"), Some(1), Some(1), "Un"),
        at("d", Some("A"), Some(2), Some(1), "Deux-un"),
        at("c", Some("A"), Some(1), Some(2), "Un-deux"),
        at("b", Some("A"), Some(1), Some(2), "Un-deux bis"),
        at("a", None, None, None, "Sans album"),
    ];
    keep(&db, "u", batch, 100 * GIB).expect("accepté");
    let titles: Vec<String> = list_music_for_user(&db, "u")
        .expect("liste")
        .into_iter()
        .map(|kept| kept.track.title)
        .collect();
    assert_eq!(titles, ["Sans album", "Un-deux", "Un-deux bis", "Deux-un", "Un"]);
}

fn album(keys: &[&str]) -> OfflineMusicCollectionInput {
    OfflineMusicCollectionInput {
        key: "album:jf:a1".to_owned(),
        kind: "album".to_owned(),
        title: "Piano".to_owned(),
        subtitle: Some("Elegant".to_owned()),
        cover_item_id: Some(JF.to_owned()),
        track_keys: keys.iter().map(|key| (*key).to_owned()).collect(),
    }
}

#[test]
fn a_collection_is_written_rewritten_and_erased_per_account() {
    let db = database();
    save_music_collection(&db, "u", &album(&["jf:2", "jf:1"]), 5).expect("écrite");
    save_music_collection(&db, "u", &album(&["jf:1", "jf:2"]), 6).expect("réécrite");
    let listed = list_music_collections(&db, "u").expect("liste");
    assert_eq!(listed.len(), 1);
    let only = &listed[0];
    assert_eq!(
        (
            only.key.as_str(),
            only.kind.as_str(),
            only.title.as_str(),
            only.subtitle.as_deref()
        ),
        ("album:jf:a1", "album", "Piano", Some("Elegant"))
    );
    assert_eq!((only.cover_item_id.as_deref(), only.updated_at), (Some(JF), 6));
    assert_eq!(only.track_keys, ["jf:1", "jf:2"]);
    let raw: String = db
        .query_row("SELECT track_keys_json FROM music_collections", [], |row| row.get(0))
        .expect("lu");
    assert_eq!(raw, r#"["jf:1","jf:2"]"#, "le JSON de JSON.stringify");
    assert_eq!(list_music_collections(&db, "v").expect("liste"), []);
    delete_music_collection(&db, "u", "album:jf:a1").expect("effacée");
    assert_eq!(list_music_collections(&db, "u").expect("liste"), []);
}

#[test]
fn an_unknown_kind_reads_as_an_album_and_unreadable_keys_as_none() {
    let db = database();
    db.execute(
        "INSERT INTO music_collections VALUES ('u', 'k', 'autre', 'T', NULL, NULL, '{\"a\":1}', 1, 2)",
        [],
    )
    .expect("posée");
    let listed = list_music_collections(&db, "u").expect("liste");
    assert_eq!((listed[0].kind.as_str(), listed[0].track_keys.len()), ("album", 0));
}
