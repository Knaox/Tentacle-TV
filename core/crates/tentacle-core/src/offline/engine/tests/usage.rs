//! La réparation de l'espace occupé (`usage.test.ts`) : recaler la base sur
//! le disque, et balayer ce qui n'a plus de propriétaire.
//!
//! Celui qui compte : un side-car de sous-titres ne doit JAMAIS être pris
//! pour un orphelin. Il vit dans `subs/`, que `list_files` n'atteint pas.

use std::collections::HashSet;

use rusqlite::Connection;

use super::kit::{claim, light_spec, original_spec};
use crate::offline::engine::error::EngineError;
use crate::offline::engine::files::{FileStore, Volume};
use crate::offline::engine::queue::get_file;
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::engine::testing::{MemoryFiles, database, memory_volume};
use crate::offline::engine::usage::{OfflineUsageRepair, UsageRepairOptions, disk_usage, repair_usage};

const MEDIA: &str = "/racine/media/item1/original-ms1.mkv";

/// Une ligne `complete` qui annonce `bytes_done` octets.
fn completed(db: &Connection, bytes_done: i64) -> i64 {
    let file_id = claim(db, &original_spec("item1", 1_000)).file_id;
    db.execute(
        "UPDATE files SET status = 'complete', bytes_done = ? WHERE id = ?",
        [bytes_done, file_id],
    )
    .expect("le statut");
    file_id
}

fn write(files: &MemoryFiles, target: &str, content: &str) {
    files.write_bytes(target, content.as_bytes()).expect("le fichier");
}

fn repair(db: &Connection, volume: &Volume, skip: &[i64], remove_orphans: bool) -> OfflineUsageRepair {
    let skip_file_ids: HashSet<i64> = skip.iter().copied().collect();
    let options = UsageRepairOptions {
        skip_file_ids: &skip_file_ids,
        remove_orphans,
    };
    repair_usage(db, volume, 5_000, options).expect("la réparation")
}

fn report(rebased: i64, missing: i64, removed: i64) -> OfflineUsageRepair {
    OfflineUsageRepair {
        rebased,
        missing,
        removed,
    }
}

#[test]
fn a_file_bigger_than_the_database_says_rebases_the_usage() {
    let db = database();
    let (files, volume) = memory_volume();
    // Le cas réel : un remux raté laissait 884 Mo comptés pour 76.
    let file_id = completed(&db, 76);
    write(&files, MEDIA, &"x".repeat(884));

    assert_eq!(repair(&db, &volume, &[], true), report(1, 0, 0));
    let file = get_file(&db, file_id).expect("lecture").expect("présent");
    assert_eq!((file.bytes_done, file.status), (884, OfflineStatus::Complete));
    assert_eq!(disk_usage(&db).ok(), Some(884));
    // Recalé : plus rien à faire au passage suivant.
    assert_eq!(repair(&db, &volume, &[], true), report(0, 0, 0));
}

#[test]
fn a_vanished_file_goes_to_error_and_stops_taking_room() {
    let db = database();
    let (_, volume) = memory_volume();
    let file_id = completed(&db, 500);

    assert_eq!(repair(&db, &volume, &[], true), report(0, 1, 0));
    let file = get_file(&db, file_id).expect("lecture").expect("présent");
    assert_eq!(
        (file.status, file.error_code.as_deref(), file.bytes_done),
        (OfflineStatus::Error, Some("missing"), 0)
    );
    assert_eq!(disk_usage(&db).ok(), Some(0));
    // Seul un fichier `complete` est déclaré disparu : en pause, en défaut ou annulé, son absence est normale.
    for status in ["paused", "error", "canceled"] {
        db.execute("UPDATE files SET status = ?, bytes_done = 7", [status])
            .expect("le statut");
        assert_eq!(repair(&db, &volume, &[], true), report(0, 0, 0), "{status}");
        assert_eq!(disk_usage(&db).ok(), Some(7));
    }
}

#[test]
fn a_live_transfer_is_not_measured_its_file_still_grows() {
    let db = database();
    let (files, volume) = memory_volume();
    let file_id = completed(&db, 76);
    write(&files, MEDIA, &"x".repeat(884));
    // Le temporaire de son remux, dans le même dossier : on n'y touche pas non plus.
    write(&files, "/racine/media/item1/original-ms1.mkv.finalizing", "moitie");

    assert_eq!(repair(&db, &volume, &[file_id], true), report(0, 0, 0));
    assert_eq!(
        get_file(&db, file_id).expect("lecture").map(|file| file.bytes_done),
        Some(76)
    );
    assert!(files.exists("/racine/media/item1/original-ms1.mkv.finalizing"));
    // En file ou en cours, hors de la liste des vivants : jamais mesuré non plus.
    for status in ["queued", "downloading"] {
        db.execute("UPDATE files SET status = ?", [status]).expect("le statut");
        assert_eq!(repair(&db, &volume, &[], false).rebased, 0, "{status}");
    }
}

#[test]
fn the_temporary_of_an_interrupted_finalization_leaves_the_source_stays() {
    let db = database();
    let (files, volume) = memory_volume();
    completed(&db, 3);
    write(&files, MEDIA, "abc");
    write(&files, "/racine/media/item1/original-ms1.mkv.finalizing", "moitie");

    // Même sans le droit d'effacer les orphelins : ce temporaire ne sert plus à rien.
    assert_eq!(repair(&db, &volume, &[], false), report(0, 0, 1));
    assert!(files.exists(MEDIA));
    assert!(!files.exists("/racine/media/item1/original-ms1.mkv.finalizing"));
}

#[test]
fn the_part_of_a_paused_transfer_is_the_resume_it_is_left_alone() {
    let db = database();
    let (files, volume) = memory_volume();
    let file_id = completed(&db, 40);
    let part = "/racine/media/item1/original-ms1.mkv.part";
    write(&files, part, &"x".repeat(40));
    // Ce que l'iPhone range à côté suit le même sort : son jeton de reprise, le verdict d'une tâche finie.
    let (token, verdict) = (format!("{part}.resume"), format!("{part}.done"));
    write(&files, &token, "jeton");
    write(&files, &verdict, "{}");
    for status in ["paused", "queued", "downloading", "error"] {
        db.execute("UPDATE files SET status = ? WHERE id = ?", (status, file_id))
            .expect("le statut");
        assert_eq!(repair(&db, &volume, &[], true).removed, 0, "{status}");
        assert!(
            files.exists(part) && files.exists(&token) && files.exists(&verdict),
            "{status}"
        );
    }
    // Le `.part` d'un fichier complet ou annulé ne reprendra rien : il part.
    db.execute("UPDATE files SET status = 'canceled' WHERE id = ?", [file_id])
        .expect("le statut");
    assert_eq!(repair(&db, &volume, &[], false).removed, 3);
    assert!(!files.exists(part) && !files.exists(&token) && !files.exists(&verdict));
}

#[test]
fn a_media_without_a_row_is_an_orphan_only_if_allowed() {
    let db = database();
    let (files, volume) = memory_volume();
    completed(&db, 3);
    write(&files, MEDIA, "abc");
    let orphan = "/racine/media/item1/light-ms1-p720.mp4";
    write(&files, orphan, "reste d'une suppression");
    let orphan_part = "/racine/media/item1/light-ms1-p480.mp4.part";
    write(&files, orphan_part, "reste");

    assert_eq!(repair(&db, &volume, &[], false).removed, 0);
    assert!(files.exists(orphan) && files.exists(orphan_part));

    assert_eq!(repair(&db, &volume, &[], true).removed, 2);
    assert!(!files.exists(orphan) && !files.exists(orphan_part) && files.exists(MEDIA));
}

#[test]
fn a_subtitle_sidecar_or_a_music_cover_is_never_taken_for_an_orphan() {
    let db = database();
    let (files, volume) = memory_volume();
    completed(&db, 3);
    write(&files, MEDIA, "abc");
    let sidecar = "/racine/media/item1/subs/fre.vtt";
    write(&files, sidecar, "WEBVTT");
    // La pochette d'un titre de musique n'a pas de ligne dans `files`.
    let cover = "/racine/media/item1/cover.jpg";
    write(&files, cover, "jpg");
    db.execute(
        "INSERT INTO music_meta (item_id, track_key, origin, title, cover_rel, track_json, created_at, updated_at)
         VALUES ('item1', 'cle', 'jellyfin', 'Un morceau', 'media/item1/cover.jpg', '{}', 1, 1)",
        [],
    )
    .expect("la fiche de musique");

    assert_eq!(repair(&db, &volume, &[], true), report(0, 0, 0));
    assert!(files.exists(sidecar) && files.exists(cover));
}

#[test]
fn the_usage_sums_every_file_partials_included() {
    let db = database();
    assert_eq!(disk_usage(&db).ok(), Some(0));
    completed(&db, 884);
    let partial = claim(&db, &light_spec("item2", "ms2")).file_id;
    db.execute("UPDATE files SET bytes_done = 116 WHERE id = ?", [partial])
        .expect("l'avancement");
    assert_eq!(disk_usage(&db).ok(), Some(1_000));
}

#[test]
fn a_path_that_leaves_the_root_stops_the_repair() {
    // Une base abîmée : le chemin relatif d'une ligne sort de la racine.
    let db = database();
    let (files, volume) = memory_volume();
    let file_id = completed(&db, 3);
    db.execute(
        "UPDATE files SET rel_path = '../ailleurs/x.mkv' WHERE id = ?",
        [file_id],
    )
    .expect("le chemin");
    let nothing = HashSet::new();
    let options = UsageRepairOptions {
        skip_file_ids: &nothing,
        remove_orphans: true,
    };
    let refused = repair_usage(&db, &volume, 5_000, options);
    assert!(matches!(refused, Err(EngineError::InvalidPath)));
    // Un fichier du dossier dont le nom ne peut pas être un chemin sûr : pareil, rien n'est effacé à l'aveugle.
    db.execute(
        "UPDATE files SET rel_path = 'media/item1/original-ms1.mkv' WHERE id = ?",
        [file_id],
    )
    .expect("le chemin");
    write(&files, MEDIA, "abc");
    write(&files, "/racine/media/item1/50%.finalizing", "x");
    assert!(matches!(
        repair_usage(&db, &volume, 5_000, options),
        Err(EngineError::InvalidPath)
    ));
    assert!(files.exists("/racine/media/item1/50%.finalizing"));
}
