//! La source locale, au-delà de `playback.test.ts` : ce qui appartient au
//! compte, l'ordre des side-cars, et les noms sous lesquels elle traverse.

use rusqlite::params;

use super::local_kit::{REL, claim, seed_complete, spec, write_media};
use crate::offline::engine::local_playback::{local_source, set_playback_state};
use crate::offline::engine::testing::{database, memory_volume};

#[test]
fn the_claim_settings_and_the_seen_state_are_those_of_the_account() {
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "1234");
    let file = seed_complete(&db, 4);
    let mut other = spec();
    other.user_id = "autre".to_owned();
    claim(&db, &other);
    db.execute(
        "UPDATE claims SET auto_delete_after_watch = 1, auto_delete_delay_minutes = 30,
                delete_scheduled_at = 2800 WHERE jellyfin_user_id = ? AND file_id = ?",
        params!["u", file],
    )
    .expect("réglage du claim");
    set_playback_state(&db, "u", "item1", 9_000, true, false, 2_000).expect("progression");

    let mine = local_source(&db, &volume, "u", "item1", 3_000)
        .expect("lecture")
        .expect("une source lisible");
    assert_eq!((mine.position_ticks, mine.played), (9_000, true));
    assert_eq!(
        (
            mine.auto_delete_after_watch,
            mine.auto_delete_delay_minutes,
            mine.delete_scheduled_at
        ),
        (true, 30, Some(2_800))
    );

    // Le même fichier, vu par l'autre compte : SES réglages, SA progression.
    let theirs = local_source(&db, &volume, "autre", "item1", 3_000)
        .expect("lecture")
        .expect("une source lisible");
    assert_eq!(theirs.file_id, file);
    assert_eq!((theirs.position_ticks, theirs.played), (0, false));
    assert_eq!(
        (theirs.auto_delete_after_watch, theirs.delete_scheduled_at),
        (false, None)
    );
}

#[test]
fn the_subtitles_sort_like_locale_compare_and_only_files_count() {
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "1234");
    for name in ["b.srt", "B.srt", "a.srt", "10-eng.srt", "2-eng.srt", "2-eng.ass"] {
        write_media(&files, &format!("media/item1/subs/{name}"), "1");
    }
    // Un sous-dossier n'est pas un side-car.
    write_media(&files, "media/item1/subs/vieux/1-eng.srt", "1");
    seed_complete(&db, 4);

    let source = local_source(&db, &volume, "u", "item1", 3_000)
        .expect("lecture")
        .expect("une source lisible");

    // `localeCompare` (relevé sur Node) : chiffres avant lettres, sans lecture
    // numérique (« 10 » avant « 2 »), la minuscule avant sa majuscule — pas
    // l'ordre des octets, qui rangerait « B » avant « a ».
    let names: Vec<&str> = source.subtitle_files.iter().map(|sub| sub.file_name.as_str()).collect();
    assert_eq!(
        names,
        ["10-eng.srt", "2-eng.ass", "2-eng.srt", "a.srt", "b.srt", "B.srt"]
    );
    assert_eq!(
        source.subtitle_files[1].absolute_path,
        "/racine/media/item1/subs/2-eng.ass"
    );
}

#[test]
fn a_title_whose_subtitle_folder_cannot_be_named_has_no_sidecar() {
    // Un identifiant que `safe_join` refuse (un `%`) : pas de dossier `subs`, donc aucune piste — sans erreur.
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "1234");
    let mut odd = spec();
    odd.identity.item_id = "a%b".to_owned();
    let file = claim(&db, &odd);
    db.execute("UPDATE files SET status = 'complete' WHERE id = ?", [file])
        .expect("complet");

    let source = local_source(&db, &volume, "u", "a%b", 3_000)
        .expect("lecture")
        .expect("le média, lui, est lisible");
    assert!(source.subtitle_files.is_empty());
}

#[test]
fn the_source_crosses_the_door_under_its_typescript_names() {
    // Sans progression, sans réglage ni méta : tout est au repos, et rien ne manque.
    let db = database();
    let (files, volume) = memory_volume();
    write_media(&files, REL, "1234");
    write_media(&files, "media/item1/subs/1-eng.srt", "1");
    let file = seed_complete(&db, 4);

    let source = local_source(&db, &volume, "u", "item1", 3_000).expect("lecture");
    let json = serde_json::to_value(source).expect("sérialisable");

    assert_eq!(
        json,
        serde_json::json!({
            "fileId": file,
            "variant": "original",
            "absolutePath": "/racine/media/item1/original-ms1.mkv",
            "subtitleFiles": [{ "absolutePath": "/racine/media/item1/subs/1-eng.srt", "fileName": "1-eng.srt" }],
            "positionTicks": 0,
            "played": false,
            "autoDeleteAfterWatch": false,
            "autoDeleteDelayMinutes": 0,
            "deleteScheduledAt": null,
            "title": null,
            "seriesName": null,
            "runtimeTicks": null,
            "indexNumber": null,
            "parentIndexNumber": null,
            "libraryId": null,
            "seriesId": null,
            "audioStreamIndex": null,
        })
    );
}
