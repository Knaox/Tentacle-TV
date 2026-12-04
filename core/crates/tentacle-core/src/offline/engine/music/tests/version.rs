//! La VERSION d'un fichier de musique gardé (vague 4K, K-6) : le serveur a remplacé le fichier d'un
//! titre gardé — la nouvelle version se garde à côté de l'ancienne, qui reste lisible jusqu'au bout.

use rusqlite::{Connection, params};

use super::base::{JF, track};
use crate::offline::engine::music::keep::{OfflineMusicKeepItem, enqueue_music_batch};
use crate::offline::engine::music::library::list_music_for_user;
use crate::offline::engine::paths::CAPACITY_MARGIN_BYTES;
use crate::offline::engine::store::delete_claim;
use crate::offline::engine::testing::{database, memory_volume};

const GIB: i64 = 1024 * 1024 * 1024;

fn sized(size: i64) -> OfflineMusicKeepItem {
    OfflineMusicKeepItem {
        expected_size: Some(size),
        ..track()
    }
}

fn keep(db: &Connection, item: OfflineMusicKeepItem) -> i64 {
    enqueue_music_batch(db, "u", vec![item], 100 * GIB, 1_000, CAPACITY_MARGIN_BYTES, None)
        .expect("accepté")
        .file_ids[0]
}

fn set_status(db: &Connection, file_id: i64, status: &str) {
    db.execute("UPDATE files SET status = ? WHERE id = ?", params![status, file_id])
        .expect("statut");
}

fn row(db: &Connection, file_id: i64) -> (String, String, Option<i64>, String) {
    db.query_row(
        "SELECT media_source_id, rel_path, expected_size, status FROM files WHERE id = ?",
        params![file_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )
    .expect("la ligne")
}

#[test]
fn le_fichier_du_serveur_a_change_la_nouvelle_version_se_garde_a_cote_de_l_ancienne() {
    let db = database();
    let old = keep(&db, sized(3));
    set_status(&db, old, "complete");

    let new = keep(&db, sized(5));
    assert_ne!(new, old, "une ligne de plus, jamais l'ancienne réécrite");
    assert_eq!(
        row(&db, new),
        (
            format!("{JF}@5"),
            format!("media/{JF}/audio-original-5.flac"),
            Some(5),
            "queued".to_owned()
        )
    );
    // L'ancienne copie n'a pas bougé : elle reste lisible tant que la nouvelle n'est pas complète.
    assert_eq!(
        row(&db, old),
        (
            JF.to_owned(),
            format!("media/{JF}/audio-original.flac"),
            Some(3),
            "complete".to_owned()
        )
    );
    // Les deux copies du MÊME titre, pour la tenue à jour.
    let kept = list_music_for_user(&db, "u").expect("la liste");
    let keys: Vec<&str> = kept.iter().map(|copy| copy.track.track_key.as_str()).collect();
    assert_eq!(keys, [format!("jf:{JF}"), format!("jf:{JF}")]);

    // Redemandée (un autre passage) : on s'accroche à la version déjà en file.
    assert_eq!(keep(&db, sized(5)), new);
    // La taille d'avant redemandée : l'ancienne ligne, jamais une troisième.
    assert_eq!(keep(&db, sized(3)), old);
}

#[test]
fn l_ancienne_copie_retiree_la_fiche_et_la_nouvelle_restent() {
    let db = database();
    let (_, volume) = memory_volume();
    let old = keep(&db, sized(3));
    set_status(&db, old, "complete");
    let new = keep(&db, sized(5));
    set_status(&db, new, "complete");

    let outcome = delete_claim(&db, &volume, "u", old).expect("retirée");
    assert!(
        outcome.file_deleted && !outcome.meta_deleted,
        "la fiche reste avec la nouvelle copie"
    );
    let kept = list_music_for_user(&db, "u").expect("la liste");
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].track.file_id, kept[0].track.expected_size), (new, Some(5)));
    // Une version encore : comptée contre la copie en place, jamais contre la première.
    let third = keep(&db, sized(8));
    assert_eq!(row(&db, third).1, format!("media/{JF}/audio-original-8.flac"));
}

#[test]
fn une_copie_annulee_ou_sans_taille_ne_fait_pas_une_version() {
    let db = database();
    let first = keep(&db, sized(3));
    set_status(&db, first, "canceled");
    // Annulée : la même ligne repart, à la taille d'aujourd'hui.
    assert_eq!(keep(&db, sized(5)), first);
    assert_eq!(row(&db, first).2, Some(5));
    assert_eq!(row(&db, first).3, "queued");

    // Un Allégé (pas de taille exacte) n'a jamais de version.
    let light = OfflineMusicKeepItem {
        variant: "light".to_owned(),
        preset: Some("a256".to_owned()),
        expected_size: None,
        estimated_size: Some(10),
        ..track()
    };
    let light_id = keep(&db, light.clone());
    assert_eq!(keep(&db, light), light_id);
    assert_eq!(row(&db, light_id).0, JF);
}
