//! La musique de la BIBLIOTHÈQUE gardée en DIRECT (sans serveur) : son fichier
//! tiré de Jellyfin (`/Items/<id>/Download`), sa pochette sur CE Jellyfin.

use super::base::{JF, track};
use crate::offline::engine::music::art_url::is_session_jellyfin_art;
use crate::offline::engine::music::keep::{OfflineMusicKeepItem, enqueue_music_batch};
use crate::offline::engine::music::keys::{is_items_download_path, is_library_download_path};
use crate::offline::engine::paths::CAPACITY_MARGIN_BYTES;
use crate::offline::engine::testing::database;
use crate::offline::rules::retry::prepared_by_server;

const BASE: &str = "http://192.168.1.20:8096";
/// Bien au-delà de la marge d'espace (2 Gio).
const FREE: i64 = 100 * 1024 * 1024 * 1024;

fn direct_track() -> OfflineMusicKeepItem {
    OfflineMusicKeepItem {
        source_path: format!("/Items/{JF}/Download"),
        artwork_path: Some(format!("{BASE}/Items/{JF}/Images/Primary?tag=abc123")),
        ..track()
    }
}

#[test]
fn only_the_download_of_its_own_key_is_accepted() {
    let key = format!("jf:{JF}");
    assert!(is_library_download_path(&format!("/Items/{JF}/Download"), &key));
    assert!(!is_library_download_path("/Items/autre/Download", &key));
    assert!(!is_library_download_path(&format!("/Items/{JF}/Download?x=1"), &key));
    assert!(!is_library_download_path(
        &format!("/Items/{JF}/Download"),
        "ext:sillon:x"
    ));
    assert!(is_items_download_path(&format!("/Items/{JF}/Download")));
    assert!(!is_items_download_path("/api/downloads/original/x"));
}

#[test]
fn a_direct_track_is_kept_with_its_jellyfin_artwork() {
    let db = database();
    let outcome = enqueue_music_batch(
        &db,
        "u",
        vec![direct_track()],
        FREE,
        1,
        CAPACITY_MARGIN_BYTES,
        Some(BASE),
    )
    .expect("pris");
    assert!(outcome.accepted);
    let artwork: Option<String> = db
        .query_row("SELECT artwork_path FROM music_meta", [], |row| row.get(0))
        .expect("une ligne");
    assert_eq!(artwork, Some(format!("{BASE}/Items/{JF}/Images/Primary?tag=abc123")));
}

#[test]
fn a_foreign_or_tokened_artwork_is_dropped_but_the_track_stays() {
    for artwork in [
        format!("https://ailleurs.example/Items/{JF}/Images/Primary"),
        format!("{BASE}/Items/{JF}/Images/Primary?api_key=secret"),
        format!("{BASE}/Items/{JF}/Download"),
    ] {
        let db = database();
        let item = OfflineMusicKeepItem {
            artwork_path: Some(artwork.clone()),
            ..direct_track()
        };
        let outcome = enqueue_music_batch(&db, "u", vec![item], FREE, 1, CAPACITY_MARGIN_BYTES, Some(BASE));
        assert!(outcome.expect("pris").accepted, "{artwork}");
        let kept: Option<String> = db
            .query_row("SELECT artwork_path FROM music_meta", [], |row| row.get(0))
            .expect("une ligne");
        assert_eq!(kept, None, "{artwork}");
    }
    assert!(!is_session_jellyfin_art(
        &format!("{BASE}/Items/{JF}/Images/Primary"),
        ""
    ));
}

#[test]
fn the_download_must_name_its_own_track() {
    let db = database();
    let outcome = enqueue_music_batch(&db, "u", vec![direct_track()], FREE, 1, CAPACITY_MARGIN_BYTES, None);
    assert!(
        outcome.expect("pris").accepted,
        "le chemin de la bibliothèque reste valable"
    );
    let outcome = enqueue_music_batch(
        &db,
        "u",
        vec![OfflineMusicKeepItem {
            source_path: "/Items/autre/Download".to_owned(),
            ..direct_track()
        }],
        FREE,
        1,
        CAPACITY_MARGIN_BYTES,
        None,
    );
    assert!(outcome.is_err(), "un autre identifiant que celui de la clé");
}

#[test]
fn a_jellyfin_download_never_waits_for_a_server_preparation() {
    assert!(!prepared_by_server(Some(&format!("/Items/{JF}/Download"))));
    assert!(prepared_by_server(Some("/api/plugins/sillon/music/offline/x")));
    assert!(!prepared_by_server(None));
}
