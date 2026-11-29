//! Les listes (`listing.test.ts`, « listes ») : le cloisonnement par compte
//! ne se remarque qu'au moment où il manque.

use rusqlite::{Connection, params};

use super::kit::{claim, light_spec, mark_watched, one_claim, spec, spec_of};
use crate::offline::engine::listing::{OfflineKind, OfflineListEntry, list_for_user, state_for_item};
use crate::offline::engine::meta::{LibraryRef, MetaSpec, set_library, upsert_item_meta};
use crate::offline::engine::queue::{set_paused_by_user, set_status};
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::engine::store::ClaimSpec;
use crate::offline::engine::testing::database;

fn list(db: &Connection, user_id: &str) -> Vec<OfflineListEntry> {
    list_for_user(db, user_id).expect("la liste")
}

fn first(db: &Connection, user_id: &str) -> OfflineListEntry {
    list(db, user_id).into_iter().next().expect("une entrée")
}

fn state(db: &Connection, user_id: &str, item_id: &str) -> Option<OfflineListEntry> {
    state_for_item(db, user_id, item_id).expect("l'état")
}

fn item_ids(db: &Connection, user_id: &str) -> Vec<String> {
    list(db, user_id).into_iter().map(|entry| entry.file.item_id).collect()
}

fn film_meta(library_id: Option<&str>) -> MetaSpec {
    MetaSpec {
        item_id: "item1".to_owned(),
        kind: "movie".to_owned(),
        series_id: None,
        season_id: None,
        library_id: library_id.map(str::to_owned),
        runtime_ticks: None,
        title: Some("Un film".to_owned()),
        series_name: None,
        index_number: None,
        parent_index_number: None,
    }
}

#[test]
fn lists_are_partitioned_by_account() {
    let db = database();
    claim(&db, &spec_of("userA"));
    claim(
        &db,
        &ClaimSpec {
            user_id: "userB".to_owned(),
            ..light_spec("item2", "ms2")
        },
    );
    assert_eq!(item_ids(&db, "userA"), ["item1"]);
    assert_eq!(item_ids(&db, "userB"), ["item2"]);
    assert_eq!(list(&db, "userC"), []);
}

#[test]
fn the_internal_sidecar_list_never_crosses_only_its_count_does() {
    let db = database();
    let file_id = one_claim(&db);
    db.execute(
        "UPDATE files SET subtitles_json = ? WHERE id = ?",
        params![r#"[{"index":3}]"#, file_id],
    )
    .expect("la liste interne");

    let entry = first(&db, "u");
    let written = serde_json::to_string(&entry).expect("l'entrée s'écrit");
    assert!(!written.contains("subtitlesJson") && !written.contains("subtitles_json"));
    // Une entrée incomplète ne compte pas parmi les sous-titres prévus.
    assert_eq!(entry.subtitles_expected, 0);

    db.execute(
        "UPDATE files SET subtitles_json = ?, subtitles_done = 1 WHERE id = ?",
        params![
            r#"[{"index":3,"format":"srt","langTag":"fre"},{"index":5,"format":"vtt"}]"#,
            file_id
        ],
    )
    .expect("la liste interne");
    let entry = first(&db, "u");
    assert_eq!((entry.subtitles_expected, entry.file.subtitles_done), (2, Some(1)));
}

#[test]
fn an_entry_is_written_with_the_names_and_the_order_the_page_reads() {
    let db = database();
    one_claim(&db);
    assert_eq!(
        serde_json::to_string(&first(&db, "u")).expect("l'entrée s'écrit"),
        concat!(
            r#"{"id":1,"itemId":"item1","mediaSourceId":"ms1","variant":"original","preset":null,"#,
            r#""relPath":"media/item1/original-ms1.mkv","expectedSize":4,"bytesDone":0,"status":"queued","#,
            r#""errorCode":null,"audioStreamIndex":null,"burnSubtitleIndex":null,"retryCount":0,"#,
            r#""lastErrorAt":null,"nextRetryAt":null,"phase":null,"subtitlesDone":null,"sourcePath":null,"#,
            r#""subtitlesExpected":0,"title":null,"seriesName":null,"kind":null,"seriesId":null,"seasonId":null,"#,
            r#""libraryId":null,"libraryName":null,"libraryType":null,"indexNumber":null,"parentIndexNumber":null,"#,
            r#""runtimeTicks":null,"autoDeleteAfterWatch":false,"autoDeleteDelayMinutes":0,"#,
            r#""deleteScheduledAt":null,"played":false,"positionTicks":0,"createdAt":1000,"lastPlayedAt":null,"#,
            r#""pausedByUser":false}"#
        )
    );
}

#[test]
fn entries_carry_the_library_the_title_comes_from() {
    let db = database();
    one_claim(&db);
    assert_eq!(first(&db, "u").library_id, None);
    upsert_item_meta(&db, &film_meta(Some("lib-animes")), 1_000).expect("la fiche");
    let entry = first(&db, "u");
    assert_eq!(entry.library_id.as_deref(), Some("lib-animes"));
    assert_eq!(
        (entry.kind, entry.title.as_deref()),
        (Some(OfflineKind::Movie), Some("Un film"))
    );

    // La photo de fiche pose ensuite le nom et le type de la bibliothèque.
    let library = LibraryRef {
        id: "lib-animes".to_owned(),
        name: Some("Animés".to_owned()),
        collection_type: Some("tvshows".to_owned()),
    };
    set_library(&db, "item1", &library).expect("la bibliothèque");
    let entry = first(&db, "u");
    assert_eq!(
        (entry.library_name.as_deref(), entry.library_type.as_deref()),
        (Some("Animés"), Some("tvshows"))
    );
}

#[test]
fn entries_carry_the_progress_of_the_account() {
    let db = database();
    one_claim(&db);
    // Jamais ouvert : jointure externe, SQLite rend NULL — une progression NEUTRE, pas une erreur.
    let entry = first(&db, "u");
    assert_eq!(
        (entry.played, entry.position_ticks, entry.last_played_at),
        (false, 0, None)
    );

    mark_watched(&db, "u", "item1");
    let entry = first(&db, "u");
    assert_eq!((entry.played, entry.last_played_at), (true, Some(1)));
    let state = state(&db, "u", "item1").expect("l'état");
    assert_eq!((state.played, state.last_played_at), (true, Some(1)));
    db.execute("UPDATE playback_state SET position_ticks = 36000000000, played = 0", [])
        .expect("la position");
    let entry = first(&db, "u");
    assert_eq!((entry.played, entry.position_ticks), (false, 36_000_000_000));
}

#[test]
fn the_progress_of_another_account_is_never_shown() {
    // Deux personnes partagent le même fichier et n'en sont pas au même endroit.
    let db = database();
    claim(&db, &spec_of("userA"));
    claim(&db, &spec_of("userB"));
    mark_watched(&db, "userA", "item1");
    assert!(first(&db, "userA").played);
    assert!(!first(&db, "userB").played);
}

#[test]
fn entries_carry_the_date_the_file_was_added_in_milliseconds_newest_first() {
    let db = database();
    claim(
        &db,
        &ClaimSpec {
            now_ms: 1_700_000_000_000,
            ..spec()
        },
    );
    assert_eq!(first(&db, "u").created_at, 1_700_000_000_000);
    claim(
        &db,
        &ClaimSpec {
            now_ms: 1_700_000_000_500,
            ..light_spec("item2", "ms2")
        },
    );
    claim(
        &db,
        &ClaimSpec {
            now_ms: 1_700_000_000_500,
            ..light_spec("item3", "ms3")
        },
    );
    // Le plus récent d'abord ; à date égale, le dernier créé.
    assert_eq!(item_ids(&db, "u"), ["item3", "item2", "item1"]);
}

#[test]
fn an_explicit_pause_is_told_apart_from_a_system_pause() {
    let db = database();
    let file_id = one_claim(&db);
    set_status(&db, file_id, OfflineStatus::Paused, None, 2_000).expect("la pause");
    assert!(!first(&db, "u").paused_by_user);

    set_paused_by_user(&db, file_id, true).expect("la pause voulue");
    assert!(first(&db, "u").paused_by_user);
    assert!(state(&db, "u", "item1").expect("l'état").paused_by_user);
}

#[test]
fn the_state_of_a_title_prefers_the_complete_file() {
    let db = database();
    claim(&db, &light_spec("item1", "ms1"));
    let original = one_claim(&db);
    db.execute("UPDATE files SET status = 'complete' WHERE id = ?", [original])
        .expect("le statut");
    assert_eq!(state(&db, "u", "item1").map(|entry| entry.file.id), Some(original));
    assert_eq!(state(&db, "u", "inconnu"), None);
    // Un autre compte n'en voit rien.
    assert_eq!(state(&db, "autre", "item1"), None);
    // Rien de complet : l'Original d'abord, sinon le transfert le plus récent.
    db.execute("UPDATE files SET status = 'queued'", []).expect("le statut");
    assert_eq!(state(&db, "u", "item1").map(|entry| entry.file.id), Some(original));
    db.execute("UPDATE files SET status = 'complete' WHERE id != ?", [original])
        .expect("le statut");
    assert_ne!(state(&db, "u", "item1").map(|entry| entry.file.id), Some(original));
}

#[test]
fn a_title_without_meta_stays_listed_a_music_title_never_is() {
    // `LEFT JOIN` sur `item_meta` : un fichier dont la fiche a été purgée ne disparaît pas de la liste.
    let db = database();
    one_claim(&db);
    upsert_item_meta(&db, &film_meta(None), 1_000).expect("la fiche");
    db.execute("DELETE FROM item_meta", []).expect("la purge");
    let entry = first(&db, "u");
    assert_eq!(
        (entry.file.item_id.as_str(), entry.title, entry.kind),
        ("item1", None, None)
    );

    // Les titres de MUSIQUE ont leur liste (Octave) : jamais dans celle-ci.
    db.execute(
        "INSERT INTO music_meta (item_id, track_key, origin, title, track_json, created_at, updated_at)
         VALUES ('item1', 'cle', 'jellyfin', 'Un morceau', '{}', 1, 1)",
        [],
    )
    .expect("la fiche de musique");
    assert_eq!(list(&db, "u"), []);
    // L'état par titre, lui, ne filtre pas la musique (le TypeScript non plus).
    assert!(state(&db, "u", "item1").is_some());
}

#[test]
fn a_kind_the_code_does_not_know_fails_with_the_column_name() {
    let db = database();
    one_claim(&db);
    upsert_item_meta(&db, &film_meta(None), 1_000).expect("la fiche");
    db.execute_batch("PRAGMA ignore_check_constraints = ON; UPDATE item_meta SET kind = 'serie';")
        .expect("une base incohérente");
    assert!(list_for_user(&db, "u").is_err());
}
