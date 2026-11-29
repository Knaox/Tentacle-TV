//! La résolution de source (`store.test.ts`, « resolution de source ») et le
//! `mediaSourceId` d'un titre (`fileLookup.ts`).

use super::local_kit::{claim, light_spec, spec};
use crate::offline::engine::file_lookup::{complete_file_for_item, first_media_source_id};
use crate::offline::engine::queue::set_status;
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};
use crate::offline::engine::testing::database;

#[test]
fn the_complete_original_wins_over_the_light() {
    let db = database();
    // L'Allégé naît le PREMIER : seul le tri par variante fait passer l'Original devant.
    let light = claim(&db, &light_spec());
    let original = claim(&db, &spec());
    db.execute("UPDATE files SET status = 'complete'", [])
        .expect("tout est complet");

    let best = complete_file_for_item(&db, "u", "item1")
        .expect("lecture")
        .expect("un fichier lisible");

    assert_eq!(best.id, original);
    assert_ne!(best.id, light);
    assert_eq!(best.variant, OfflineVariant::Original);
    // Un autre compte ne voit rien.
    assert!(
        complete_file_for_item(&db, "autre", "item1")
            .expect("lecture")
            .is_none()
    );
    // Un autre titre non plus.
    assert!(complete_file_for_item(&db, "u", "item2").expect("lecture").is_none());
}

#[test]
fn an_incomplete_file_is_never_presented_as_readable() {
    let db = database();
    let file = claim(&db, &spec());

    assert!(complete_file_for_item(&db, "u", "item1").expect("lecture").is_none());

    // Aucun des statuts d'avant la fin n'y passe.
    for status in [
        OfflineStatus::Downloading,
        OfflineStatus::Paused,
        OfflineStatus::Error,
        OfflineStatus::Canceled,
    ] {
        set_status(&db, file, status, None, 2_000).expect("statut");
        assert!(
            complete_file_for_item(&db, "u", "item1").expect("lecture").is_none(),
            "{status:?}"
        );
    }
    set_status(&db, file, OfflineStatus::Complete, None, 3_000).expect("statut");
    let found = complete_file_for_item(&db, "u", "item1").expect("lecture");
    assert_eq!(found.map(|found| found.id), Some(file));
}

#[test]
fn a_complete_light_serves_while_the_original_is_still_on_its_way() {
    let db = database();
    let original = claim(&db, &spec());
    let light = claim(&db, &light_spec());
    set_status(&db, light, OfflineStatus::Complete, None, 2_000).expect("statut");

    // L'Original passe devant un Allégé COMPLET seulement s'il l'est lui-même.
    let best = complete_file_for_item(&db, "u", "item1")
        .expect("lecture")
        .expect("l'Allégé est lisible");
    assert_eq!((best.id, best.variant), (light, OfflineVariant::Light));
    assert_eq!(best.preset.as_deref(), Some("p720"));

    set_status(&db, original, OfflineStatus::Complete, None, 3_000).expect("statut");
    let best = complete_file_for_item(&db, "u", "item1").expect("lecture");
    assert_eq!(best.map(|best| best.id), Some(original));
}

#[test]
fn the_file_of_another_account_is_not_mine_even_when_shared() {
    let db = database();
    let mut mine = spec();
    mine.user_id = "userA".to_owned();
    let file = claim(&db, &mine);
    set_status(&db, file, OfflineStatus::Complete, None, 2_000).expect("statut");
    assert!(
        complete_file_for_item(&db, "userB", "item1")
            .expect("lecture")
            .is_none()
    );

    // Le second compte s'accroche au MÊME fichier : il le voit alors.
    let mut theirs = spec();
    theirs.user_id = "userB".to_owned();
    assert_eq!(claim(&db, &theirs), file);
    let found = complete_file_for_item(&db, "userB", "item1").expect("lecture");
    assert_eq!(found.map(|found| found.id), Some(file));
}

#[test]
fn the_media_source_of_a_title_is_the_one_of_its_latest_file() {
    let db = database();
    assert_eq!(first_media_source_id(&db, "item1").expect("lecture"), None);

    claim(&db, &spec());
    assert_eq!(
        first_media_source_id(&db, "item1").expect("lecture").as_deref(),
        Some("ms1")
    );

    // Un fichier plus récent, d'une autre source : c'est la sienne — sans égard au statut ni au compte.
    let mut newer = light_spec();
    newer.identity.media_source_id = "ms2".to_owned();
    newer.user_id = "autre".to_owned();
    claim(&db, &newer);
    assert_eq!(
        first_media_source_id(&db, "item1").expect("lecture").as_deref(),
        Some("ms2")
    );
    assert_eq!(first_media_source_id(&db, "item2").expect("lecture"), None);
}
