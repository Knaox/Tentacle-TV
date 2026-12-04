//! La VERSION d'un ALLÉGÉ gardé (vague 4L) : le plan marque le chemin de la version de sa source (`&v=<taille>`) ;
//! un Allégé tiré d'une AUTRE source se garde à côté de l'ancien, et une copie d'avant la marque tient.

use rusqlite::{Connection, params};

use super::base::{JF, track};
use crate::offline::engine::music::keep::{OfflineMusicKeepItem, enqueue_music_batch};
use crate::offline::engine::paths::CAPACITY_MARGIN_BYTES;
use crate::offline::engine::testing::database;

const GIB: i64 = 1024 * 1024 * 1024;

fn light(version: Option<i64>) -> OfflineMusicKeepItem {
    let mark = version.map(|v| format!("&v={v}")).unwrap_or_default();
    OfflineMusicKeepItem {
        variant: "light".to_owned(),
        preset: Some("a256".to_owned()),
        container_ext: "m4a".to_owned(),
        expected_size: None,
        estimated_size: Some(5),
        source_path: format!("/api/downloads/light/{JF}?mediaSourceId={JF}&preset=a256{mark}"),
        ..track()
    }
}

fn keep(db: &Connection, item: OfflineMusicKeepItem) -> i64 {
    enqueue_music_batch(db, "u", vec![item], 100 * GIB, 1_000, CAPACITY_MARGIN_BYTES, None)
        .expect("accepté")
        .file_ids[0]
}

fn row(db: &Connection, file_id: i64) -> (String, String) {
    db.query_row(
        "SELECT media_source_id, rel_path FROM files WHERE id = ?",
        params![file_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .expect("la ligne")
}

#[test]
fn un_allege_d_une_autre_source_se_garde_a_cote_du_premier() {
    let db = database();
    let old = keep(&db, light(Some(100)));
    db.execute("UPDATE files SET status = 'complete' WHERE id = ?", params![old])
        .expect("complet");
    // La même source : on s'y accroche.
    assert_eq!(keep(&db, light(Some(100))), old);
    // Une autre source (fichier remplacé) : une ligne de plus, son propre fichier.
    let new = keep(&db, light(Some(200)));
    assert_ne!(new, old);
    assert_eq!(
        row(&db, new),
        (format!("{JF}@200"), format!("media/{JF}/audio-a256-200.m4a"))
    );
    assert_eq!(row(&db, old), (JF.to_owned(), format!("media/{JF}/audio-a256.m4a")));
}

#[test]
fn une_copie_d_avant_la_marque_tient() {
    let db = database();
    let old = keep(&db, light(None));
    db.execute("UPDATE files SET status = 'complete' WHERE id = ?", params![old])
        .expect("complet");
    assert_eq!(
        keep(&db, light(Some(200))),
        old,
        "aucun retransfert de ce qui est gardé à la mise à jour"
    );
}
