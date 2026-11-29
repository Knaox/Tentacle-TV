//! La source locale (`playback.test.ts`, « source locale »).
//!
//! Le contrôle d'intégrité à CHAQUE lecture est ce qui distingue un titre
//! marqué en défaut d'un lecteur qui s'ouvre sur du vide — et il ne se
//! déclenche que le jour où un fichier a été touché hors de l'application.

use super::local_kit::{REL, claim, light_spec, seed_complete, spec, write_media};
use crate::offline::engine::local_playback::{local_source, set_playback_state};
use crate::offline::engine::queue::get_file;
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};
use crate::offline::engine::store::set_light_params;
use crate::offline::engine::testing::{database, memory_volume};

#[test]
fn it_yields_the_path_the_progress_and_the_subtitles() {
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "1234");
    write_media(&files, "media/item1/subs/3-fre.srt", "1");
    write_media(&files, "media/item1/subs/1-eng.srt", "1");
    let file = seed_complete(&db, 4);
    set_playback_state(&db, "u", "item1", 5_000, false, false, 2_000).expect("progression");

    let source = local_source(&db, &volume, "u", "item1", 3_000)
        .expect("lecture")
        .expect("une source lisible");

    assert_eq!(source.file_id, file);
    assert_eq!(source.variant, OfflineVariant::Original);
    assert_eq!(source.absolute_path, "/racine/media/item1/original-ms1.mkv");
    assert_eq!(source.position_ticks, 5_000);
    assert!(!source.played);
    // Ordre stable, sinon la piste par défaut changerait d'une lecture à l'autre.
    let names: Vec<&str> = source.subtitle_files.iter().map(|sub| sub.file_name.as_str()).collect();
    assert_eq!(names, ["1-eng.srt", "3-fre.srt"]);
    assert_eq!(
        source.subtitle_files[0].absolute_path,
        "/racine/media/item1/subs/1-eng.srt"
    );
    // Lire ne touche pas au fichier.
    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!((row.status, row.error_code), (OfflineStatus::Complete, None));
}

#[test]
fn it_is_partitioned_by_account() {
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "1234");
    seed_complete(&db, 4);

    assert!(
        local_source(&db, &volume, "u", "item1", 3_000)
            .expect("lecture")
            .is_some()
    );
    assert!(
        local_source(&db, &volume, "autre", "item1", 3_000)
            .expect("lecture")
            .is_none()
    );
}

#[test]
fn a_file_truncated_outside_the_app_is_flagged() {
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "12"); // 2 octets au lieu de 4
    let file = seed_complete(&db, 4);

    assert!(
        local_source(&db, &volume, "u", "item1", 3_000)
            .expect("lecture")
            .is_none()
    );

    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!(row.status, OfflineStatus::Error);
    assert_eq!(row.error_code.as_deref(), Some("integrity"));
    // Marqué en défaut, il n'est plus proposé — et le verdict ne change plus.
    assert!(
        local_source(&db, &volume, "u", "item1", 4_000)
            .expect("lecture")
            .is_none()
    );
    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!(row.error_code.as_deref(), Some("integrity"));
}

#[test]
fn a_vanished_file_is_flagged_missing() {
    let db = database();
    let (_, volume) = memory_volume();
    let file = seed_complete(&db, 4);

    assert!(
        local_source(&db, &volume, "u", "item1", 3_000)
            .expect("lecture")
            .is_none()
    );

    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!(row.status, OfflineStatus::Error);
    assert_eq!(row.error_code.as_deref(), Some("missing"));
}

#[test]
fn a_path_out_of_the_root_reads_as_missing() {
    // Un chemin que la base ne devrait jamais porter : refusé, donc « absent ».
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "1234");
    let file = seed_complete(&db, 4);
    db.execute(
        "UPDATE files SET rel_path = '../ailleurs/film.mkv' WHERE id = ?",
        [file],
    )
    .expect("chemin abîmé");

    assert!(
        local_source(&db, &volume, "u", "item1", 3_000)
            .expect("lecture")
            .is_none()
    );
    let row = get_file(&db, file).expect("lecture").expect("présent");
    assert_eq!(row.error_code.as_deref(), Some("missing"));
}

#[test]
fn the_light_is_not_subject_to_the_size_check() {
    let db = database();
    let (files, volume) = memory_volume();
    let mut light = light_spec();
    light.expected_size = Some(99);
    write_media(&files, &light.rel_path, "court");
    let file = claim(&db, &light);
    db.execute("UPDATE files SET status = 'complete' WHERE id = ?", [file])
        .expect("complet");
    set_light_params(&db, file, Some(2), None, None).expect("paramètres");

    // La taille d'un transcodage n'est pas connue d'avance.
    let source = local_source(&db, &volume, "u", "item1", 3_000)
        .expect("lecture")
        .expect("une source lisible");
    assert_eq!(source.variant, OfflineVariant::Light);
    assert_eq!(source.absolute_path, "/racine/media/item1/light-ms1-p720.mp4");
    // La piste gardée dans l'Allégé accompagne la source.
    assert_eq!(source.audio_stream_index, Some(2));
}

#[test]
fn an_original_without_an_announced_size_is_not_checked() {
    for expected in [None, Some(0)] {
        let db = database();
        let (files, volume) = memory_volume();
        write_media(&files, REL, "n'importe quelle taille");
        let mut original = spec();
        original.expected_size = expected;
        let file = claim(&db, &original);
        db.execute("UPDATE files SET status = 'complete' WHERE id = ?", [file])
            .expect("complet");

        let source = local_source(&db, &volume, "u", "item1", 3_000).expect("lecture");
        assert!(source.is_some(), "{expected:?}");
    }
}

#[test]
fn the_denormalised_meta_comes_with_the_source() {
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "1234");
    seed_complete(&db, 4);
    db.execute(
        "INSERT INTO item_meta (item_id, kind, series_id, series_name, title, index_number,
                                parent_index_number, library_id, runtime_ticks, created_at, updated_at)
         VALUES ('item1', 'episode', 'serie-1', 'Une serie', 'Un episode', 4, 2, 'lib-1', 36000000000, 1, 1)",
        [],
    )
    .expect("la méta");

    let source = local_source(&db, &volume, "u", "item1", 3_000)
        .expect("lecture")
        .expect("une source lisible");

    // Le lecteur reste présentable en démarrage 100 % hors ligne.
    assert_eq!(source.series_name.as_deref(), Some("Une serie"));
    assert_eq!(source.title.as_deref(), Some("Un episode"));
    assert_eq!(source.index_number, Some(4));
    assert_eq!(source.parent_index_number, Some(2));
    assert_eq!(source.library_id.as_deref(), Some("lib-1"));
    // Une heure : 36 000 000 000 ticks, tels quels.
    assert_eq!(source.runtime_ticks, Some(36_000_000_000));
    // La série : sa préférence de pistes l'emporte sur celle de l'épisode.
    assert_eq!(source.series_id.as_deref(), Some("serie-1"));
}
