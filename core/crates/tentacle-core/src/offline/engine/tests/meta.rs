//! La fiche locale d'un titre (`meta.ts`) — ce qu'en disent `snapshot.test.ts`
//! et `listing.test.ts`, et ce que la table promet.

use rusqlite::Connection;

use crate::offline::engine::files::FileStore;
use crate::offline::engine::meta::{
    CURRENT_META_VERSION, LibraryRef, MetaSpec, get_spec, mark_snapshot_done, meta_version, save_bytes,
    series_primary_exists, set_library, snapshot_exists, upsert_item_meta,
};
use crate::offline::engine::testing::{database, memory_volume};

/// `specEpisode()` de `snapshot.test.ts`.
pub fn spec_episode() -> MetaSpec {
    MetaSpec {
        item_id: "ep1".to_owned(),
        kind: "episode".to_owned(),
        series_id: Some("serie1".to_owned()),
        season_id: Some("saison1".to_owned()),
        library_id: None,
        runtime_ticks: None,
        title: Some("Un episode".to_owned()),
        series_name: Some("Une serie".to_owned()),
        index_number: None,
        parent_index_number: None,
    }
}

fn text(db: &Connection, column: &str) -> Option<String> {
    db.query_row(
        &format!("SELECT {column} FROM item_meta WHERE item_id = 'ep1'"),
        [],
        |row| row.get(0),
    )
    .expect("la ligne existe")
}

fn integer(db: &Connection, column: &str) -> i64 {
    db.query_row(
        &format!("SELECT {column} FROM item_meta WHERE item_id = 'ep1'"),
        [],
        |row| row.get(0),
    )
    .expect("la ligne existe")
}

#[test]
fn a_spec_is_read_back_as_it_was_written() {
    let db = database();
    assert_eq!(get_spec(&db, "ep1").ok(), Some(None));
    let spec = MetaSpec {
        library_id: Some("lib-42".to_owned()),
        // Un tick Jellyfin vaut 36 000 000 000 pour une heure : au-delà de 32 bits.
        runtime_ticks: Some(36_000_000_000),
        index_number: Some(4),
        parent_index_number: Some(2),
        ..spec_episode()
    };
    upsert_item_meta(&db, &spec, 1_000).expect("écriture");
    assert_eq!(get_spec(&db, "ep1").ok(), Some(Some(spec)));
    assert_eq!((integer(&db, "created_at"), integer(&db, "updated_at")), (1_000, 1_000));
    // Un film : ni série, ni saison, ni numéros.
    let film = MetaSpec {
        item_id: "f1".to_owned(),
        kind: "movie".to_owned(),
        series_id: None,
        season_id: None,
        series_name: None,
        ..spec_episode()
    };
    upsert_item_meta(&db, &film, 1_000).expect("écriture");
    assert_eq!(get_spec(&db, "f1").ok(), Some(Some(film)));
}

#[test]
fn writing_again_without_numbers_keeps_them() {
    let db = database();
    let numbered = MetaSpec {
        index_number: Some(7),
        parent_index_number: Some(3),
        ..spec_episode()
    };
    upsert_item_meta(&db, &numbered, 1_000).expect("écriture");
    upsert_item_meta(&db, &spec_episode(), 2_000).expect("réécriture");
    let kept = get_spec(&db, "ep1").expect("lecture").expect("présent");
    assert_eq!((kept.index_number, kept.parent_index_number), (Some(7), Some(3)));
    // La création reste datée de la première fois ; la mise à jour avance.
    assert_eq!((integer(&db, "created_at"), integer(&db, "updated_at")), (1_000, 2_000));
}

#[test]
fn titles_survive_a_rewrite_that_lacks_them_the_rest_is_replaced() {
    let db = database();
    let full = MetaSpec {
        library_id: Some("lib-42".to_owned()),
        runtime_ticks: Some(900),
        ..spec_episode()
    };
    upsert_item_meta(&db, &full, 1_000).expect("écriture");
    let bare = MetaSpec {
        series_id: Some("serie2".to_owned()),
        season_id: None,
        library_id: None,
        runtime_ticks: None,
        title: None,
        series_name: None,
        ..spec_episode()
    };
    upsert_item_meta(&db, &bare, 2_000).expect("réécriture");
    let read = get_spec(&db, "ep1").expect("lecture").expect("présent");
    // `COALESCE` : titres gardés. Sans lui : série, saison, bibliothèque et durée suivent la dernière écriture.
    assert_eq!(
        (read.title.as_deref(), read.series_name.as_deref()),
        (Some("Un episode"), Some("Une serie"))
    );
    assert_eq!(
        (
            read.series_id.as_deref(),
            read.season_id,
            read.library_id,
            read.runtime_ticks
        ),
        (Some("serie2"), None, None, None)
    );
    // Un titre nouveau, lui, remplace l'ancien.
    let renamed = MetaSpec {
        title: Some("Un autre".to_owned()),
        ..spec_episode()
    };
    upsert_item_meta(&db, &renamed, 3_000).expect("réécriture");
    assert_eq!(text(&db, "title").as_deref(), Some("Un autre"));
}

#[test]
fn a_kind_the_schema_does_not_know_is_refused() {
    let db = database();
    let odd = MetaSpec {
        kind: "serie".to_owned(),
        ..spec_episode()
    };
    assert!(upsert_item_meta(&db, &odd, 1_000).is_err());
    assert_eq!(get_spec(&db, "ep1").ok(), Some(None));
}

#[test]
fn the_snapshot_version_is_zero_until_it_is_marked_done() {
    let db = database();
    // Titre inconnu : 0, pas une erreur.
    assert_eq!(meta_version(&db, "ep1").ok(), Some(0));
    upsert_item_meta(&db, &spec_episode(), 1_000).expect("écriture");
    assert_eq!(meta_version(&db, "ep1").ok(), Some(0));
    assert_eq!(text(&db, "images_state"), None);

    mark_snapshot_done(&db, "ep1", "item,primary", 2_000).expect("marque");
    assert_eq!(meta_version(&db, "ep1").ok(), Some(CURRENT_META_VERSION));
    assert_eq!(CURRENT_META_VERSION, 6);
    assert_eq!(text(&db, "images_state").as_deref(), Some("item,primary"));
    assert_eq!(integer(&db, "updated_at"), 2_000);
    // Marquer un titre inconnu ne crée rien.
    mark_snapshot_done(&db, "inconnu", "item", 3_000).expect("marque");
    assert_eq!(meta_version(&db, "inconnu").ok(), Some(0));
    // Une nouvelle mise en file ne remet pas la version à zéro.
    upsert_item_meta(&db, &spec_episode(), 4_000).expect("réécriture");
    assert_eq!(meta_version(&db, "ep1").ok(), Some(CURRENT_META_VERSION));
}

#[test]
fn the_library_carries_its_name_and_collection_type() {
    let db = database();
    upsert_item_meta(&db, &spec_episode(), 1_000).expect("écriture");
    let library = LibraryRef {
        id: "lib-animes".to_owned(),
        name: Some("Animés".to_owned()),
        collection_type: Some("tvshows".to_owned()),
    };
    set_library(&db, "ep1", &library).expect("bibliothèque");
    assert_eq!(
        get_spec(&db, "ep1")
            .expect("lecture")
            .and_then(|spec| spec.library_id)
            .as_deref(),
        Some("lib-animes")
    );
    assert_eq!(text(&db, "library_name").as_deref(), Some("Animés"));
    assert_eq!(text(&db, "library_type").as_deref(), Some("tvshows"));
    // Une photo ancienne : la bibliothèque sans nom ni type.
    let nameless = LibraryRef {
        id: "lib-2".to_owned(),
        name: None,
        collection_type: None,
    };
    set_library(&db, "ep1", &nameless).expect("bibliothèque");
    assert_eq!(
        (text(&db, "library_id").as_deref(), text(&db, "library_name")),
        (Some("lib-2"), None)
    );
}

#[test]
fn bytes_are_saved_under_the_root_and_nowhere_else() {
    let (files, volume) = memory_volume();
    assert!(!snapshot_exists(&volume, "ep1") && !series_primary_exists(&volume, "ep1"));

    assert!(save_bytes(&volume, "meta/ep1/item.json", b"{}"));
    assert!(files.has_dir("/racine/meta/ep1"));
    assert_eq!(files.text("/racine/meta/ep1/item.json").as_deref(), Some("{}"));
    assert!(snapshot_exists(&volume, "ep1") && !series_primary_exists(&volume, "ep1"));
    assert!(save_bytes(&volume, "meta/ep1/series-primary.jpg", b"jpg"));
    assert!(series_primary_exists(&volume, "ep1"));
    // Réécrire remplace.
    assert!(save_bytes(&volume, "meta/ep1/item.json", b"{\"a\":1}"));
    assert_eq!(files.text("/racine/meta/ep1/item.json").as_deref(), Some("{\"a\":1}"));

    // Un chemin qui sort de la racine, ou un disque qui refuse : `false`, jamais une erreur.
    for rel in [
        "../ailleurs/item.json",
        "meta/../../x",
        "/etc/passwd",
        "autre/ep1/item.json",
        "meta/ep%2F1/item.json",
        "",
    ] {
        assert!(!save_bytes(&volume, rel, b"x"), "{rel}");
    }
    assert!(!snapshot_exists(&volume, "../ep1"));
    files.fail_mkdirp.set(true);
    assert!(!save_bytes(&volume, "meta/ep2/item.json", b"{}"));
    assert!(!files.exists("/racine/meta/ep2/item.json"));
}
