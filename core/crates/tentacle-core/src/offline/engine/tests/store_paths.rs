//! Les claims et les chemins sûrs (`store.test.ts`, `paths.test.ts`).

use crate::offline::engine::files::FileStore;
use crate::offline::engine::paths::{
    CAPACITY_MARGIN_BYTES, InvalidPath, ensure_layout, has_capacity, media_file_exists, remove_item_media_dir,
    remove_media_file, safe_join,
};
use crate::offline::engine::queue::{get_file, set_status};
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};
use crate::offline::engine::store::{
    ClaimSpec, DeleteOutcome, claim_or_create_file, delete_claim, find_file, set_light_params, set_subtitles_done,
};
use crate::offline::engine::testing::{database, enqueue, identity, memory_volume};

#[test]
fn two_accounts_one_file() {
    let db = database();
    let first = enqueue(&db, "film", OfflineVariant::Original, "u1", 1);
    let second = enqueue(&db, "film", OfflineVariant::Original, "u2", 2);
    assert_eq!(first, second);
    let claims: i64 = db
        .query_row("SELECT COUNT(*) FROM claims WHERE file_id = ?", [first], |row| {
            row.get(0)
        })
        .expect("compte");
    assert_eq!(claims, 2);
    // Le même compte deux fois : un seul claim.
    enqueue(&db, "film", OfflineVariant::Original, "u1", 3);
    let files: i64 = db
        .query_row("SELECT COUNT(*) FROM files", [], |row| row.get(0))
        .expect("compte");
    assert_eq!(files, 1);
}

#[test]
fn the_physical_file_only_leaves_with_the_last_claim_and_takes_the_sidecars() {
    let db = database();
    let (files, volume) = memory_volume();
    let file = enqueue(&db, "film", OfflineVariant::Original, "u1", 1);
    enqueue(&db, "film", OfflineVariant::Original, "u2", 2);
    db.execute(
        "INSERT INTO item_meta (item_id, kind, created_at, updated_at) VALUES ('film', 'movie', 1, 1)",
        [],
    )
    .expect("la méta du titre");
    files
        .write_bytes("/racine/media/film/original.mkv", b"film")
        .expect("le média");
    files
        .write_bytes("/racine/media/film/subs/fr.vtt", b"WEBVTT")
        .expect("un side-car");
    files
        .write_bytes("/racine/meta/film/item.json", b"{}")
        .expect("la fiche");

    let first = delete_claim(&db, &volume, "u1", file).expect("retrait");
    assert_eq!(first, DeleteOutcome::default());
    assert!(files.exists("/racine/media/film/original.mkv"));

    let last = delete_claim(&db, &volume, "u2", file).expect("retrait");
    assert_eq!(
        last,
        DeleteOutcome {
            file_deleted: true,
            meta_deleted: true
        }
    );
    assert!(!files.exists("/racine/media/film/original.mkv"));
    assert!(!files.exists("/racine/media/film/subs/fr.vtt"));
    assert!(!files.exists("/racine/meta/film/item.json"));
    assert!(get_file(&db, file).expect("lecture").is_none());
    // Un claim inexistant ne casse rien.
    assert_eq!(
        delete_claim(&db, &volume, "u2", file).expect("retrait"),
        DeleteOutcome::default()
    );
}

#[test]
fn a_canceled_file_is_reactivated_not_duplicated() {
    let db = database();
    let file = enqueue(&db, "film", OfflineVariant::Original, "u1", 1);
    set_status(&db, file, OfflineStatus::Canceled, None, 2).expect("statut");
    let spec = ClaimSpec {
        identity: identity("film", OfflineVariant::Original, None),
        user_id: "u1".to_owned(),
        rel_path: "media/film/original.mkv".to_owned(),
        expected_size: Some(4_000),
        auto_delete_after_watch: true,
        now_ms: 3,
    };
    let outcome = claim_or_create_file(&db, &spec).expect("mise en file");
    assert_eq!((outcome.file_id, outcome.created), (file, false));
    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!(
        (row.status, row.expected_size, row.bytes_done),
        (OfflineStatus::Queued, Some(4_000), 0)
    );
}

#[test]
fn the_identity_tells_variants_and_presets_apart() {
    let db = database();
    let original = enqueue(&db, "film", OfflineVariant::Original, "u1", 1);
    let light = enqueue(&db, "film", OfflineVariant::Light, "u1", 2);
    assert_ne!(original, light);
    let other_preset = identity("film", OfflineVariant::Light, Some("p480"));
    assert_eq!(find_file(&db, &other_preset).ok(), Some(None));
    let same = identity("film", OfflineVariant::Light, Some("p720"));
    assert_eq!(find_file(&db, &same).ok(), Some(Some((light, OfflineStatus::Queued))));
}

#[test]
fn the_internal_field_never_crosses_the_door() {
    let db = database();
    let file = enqueue(&db, "film", OfflineVariant::Light, "u1", 1);
    set_light_params(&db, file, Some(2), None, Some(r#"[{"index":3}]"#)).expect("paramètres");
    set_subtitles_done(&db, "film", "film-src", 1).expect("side-cars");
    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!(row.subtitles_json.as_deref(), Some(r#"[{"index":3}]"#));
    let public = serde_json::to_value(&row).expect("sérialisable");
    assert!(public.get("subtitlesJson").is_none());
    assert_eq!(public["audioStreamIndex"], 2);
    assert_eq!(public["subtitlesDone"], 1);
    assert_eq!(public["status"], "queued");
    assert_eq!(public["variant"], "light");
}

#[test]
fn safe_join_accepts_the_two_prefixes_and_refuses_every_traversal() {
    let (_, volume) = memory_volume();
    assert_eq!(
        safe_join(&volume, "media/film/original.mkv").as_deref(),
        Ok("/racine/media/film/original.mkv")
    );
    assert_eq!(
        safe_join(&volume, "meta/film/item.json").as_deref(),
        Ok("/racine/meta/film/item.json")
    );
    assert_eq!(safe_join(&volume, "media").as_deref(), Ok("/racine/media"));
    assert_eq!(
        safe_join(&volume, "media\\film\\a.mkv").as_deref(),
        Ok("/racine/media/film/a.mkv")
    );
    for refused in [
        "",
        "../etc/passwd",
        "media/../../etc",
        "media/./a",
        "media//a",
        "/media/a",
        "autre/a",
        "media/a%2e%2e/b",
        "media/C:/a",
        "media/a:b",
        "media/..",
        "meta/film/../../../x",
        "mediaa/x",
    ] {
        assert_eq!(safe_join(&volume, refused), Err(InvalidPath), "{refused}");
    }
}

#[test]
fn the_disk_margin_is_two_gibibytes_and_strict() {
    assert_eq!(CAPACITY_MARGIN_BYTES, 2_147_483_648);
    assert!(has_capacity(
        1_000,
        1_000 + CAPACITY_MARGIN_BYTES + 1,
        CAPACITY_MARGIN_BYTES
    ));
    assert!(!has_capacity(
        1_000,
        1_000 + CAPACITY_MARGIN_BYTES,
        CAPACITY_MARGIN_BYTES
    ));
    assert!(has_capacity(10, 11, 0));
}

#[test]
fn removals_take_the_file_and_its_part_and_an_absent_file_is_no_error() {
    let (files, volume) = memory_volume();
    ensure_layout(&volume).expect("l'arborescence");
    assert!(files.has_dir("/racine/media") && files.has_dir("/racine/meta"));
    files.write_bytes("/racine/media/film/a.mkv", b"x").expect("le média");
    files
        .write_bytes("/racine/media/film/a.mkv.part", b"x")
        .expect("le reste");
    assert!(media_file_exists(&volume, "media/film/a.mkv"));
    assert!(!media_file_exists(&volume, "../hors/racine"));
    remove_media_file(&volume, "media/film/a.mkv").expect("retrait");
    assert!(!files.exists("/racine/media/film/a.mkv") && !files.exists("/racine/media/film/a.mkv.part"));
    remove_media_file(&volume, "media/film/a.mkv").expect("déjà absent : pas une erreur");
    files
        .write_bytes("/racine/media/film/subs/fr.vtt", b"WEBVTT")
        .expect("un side-car");
    remove_item_media_dir(&volume, "film").expect("retrait du dossier");
    assert!(!files.exists("/racine/media/film/subs/fr.vtt"));
    assert!(remove_media_file(&volume, "../x").is_err());
}
