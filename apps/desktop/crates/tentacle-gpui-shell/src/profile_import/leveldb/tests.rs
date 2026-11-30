//! Le lecteur LevelDB face à des bases au format exact (`writer.rs`) : séquences, effacements,
//! fichiers morts, enregistrements à cheval sur deux blocs, fin tronquée, base abîmée.

use super::format::{batch_entries, block_entries, log_records, manifest};
use super::writer::{batch, block, log_file, table, version_edit, write_db};
use super::{ReadError, read};

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("tentacle-leveldb-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_highest_sequence_wins_and_a_deletion_removes() {
    let dir = scratch("sequences");
    let old = table(&[
        (b"a", 1, Some(b"ancien")),
        (b"b", 2, Some(b"garde")),
        (b"c", 3, Some(b"efface")),
    ]);
    let logs = vec![batch(
        10,
        &[(b"a", Some(b"neuf")), (b"c", None), (b"d", Some(b"ajout"))],
    )];
    write_db(&dir, &[version_edit(5, &[4], &[])], &[(4, old)], &[(5, logs)]);
    let got = read(&dir).expect("lisible");
    assert_eq!(got.get(b"a".as_slice()).map(Vec::as_slice), Some(b"neuf".as_slice()));
    assert_eq!(got.get(b"b".as_slice()).map(Vec::as_slice), Some(b"garde".as_slice()));
    assert!(!got.contains_key(b"c".as_slice()), "effacée par le journal");
    assert_eq!(got.get(b"d".as_slice()).map(Vec::as_slice), Some(b"ajout".as_slice()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dead_files_are_not_read() {
    let dir = scratch("morts");
    // La table 3 a été compactée dans la 4 (retirée du MANIFEST) ; le journal 2 est antérieur au
    // numéro de journal vivant : ni l'un ni l'autre ne doit ressusciter une clé.
    let dead = table(&[(b"fantome", 1, Some(b"x"))]);
    let live = table(&[(b"vivant", 2, Some(b"y"))]);
    let edits = [version_edit(5, &[3], &[]), version_edit(5, &[4], &[3])];
    let old_log = vec![batch(1, &[(b"revenant", Some(b"z"))])];
    write_db(&dir, &edits, &[(3, dead), (4, live)], &[(2, old_log), (5, Vec::new())]);
    let got = read(&dir).expect("lisible");
    assert_eq!(
        got.keys().map(Vec::as_slice).collect::<Vec<_>>(),
        vec![b"vivant".as_slice()]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn without_current_everything_on_disk_is_read() {
    let dir = scratch("sans-current");
    write_db(
        &dir,
        &[version_edit(1, &[], &[])],
        &[],
        &[(1, vec![batch(1, &[(b"k", Some(b"v"))])])],
    );
    std::fs::remove_file(dir.join("CURRENT")).expect("retrait");
    assert_eq!(read(&dir).expect("lisible").len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_record_larger_than_a_block_is_reassembled() {
    let big = vec![b'v'; 80_000];
    let records = vec![batch(7, &[(b"grand", Some(&big))]), batch(8, &[(b"petit", Some(b"p"))])];
    let file = log_file(&records);
    assert!(file.len() > 64 * 1024, "à cheval sur trois blocs");
    let read_back = log_records(&file);
    assert_eq!(read_back, records);
    let entries = batch_entries(&read_back[0]).expect("lot");
    assert_eq!(entries[0].2.as_deref().map(<[u8]>::len), Some(80_000));
}

#[test]
fn a_truncated_tail_stops_reading_without_error() {
    let mut file = log_file(&[batch(1, &[(b"k", Some(b"v"))]), batch(2, &[(b"l", Some(b"w"))])]);
    file.truncate(file.len() - 3);
    assert_eq!(log_records(&file).len(), 1);
}

#[test]
fn block_entries_rebuild_shared_prefixes() {
    let entries = vec![
        (b"tentacle_token".to_vec(), b"1".to_vec()),
        (b"tentacle_user".to_vec(), b"2".to_vec()),
        (b"zzz".to_vec(), Vec::new()),
    ];
    assert_eq!(block_entries(&block(&entries)).expect("bloc lisible"), entries);
    assert!(block_entries(&[1, 2]).is_err(), "trop court");
    assert!(
        block_entries(&[0, 0, 0, 0, 9, 0, 0, 0]).is_err(),
        "redémarrages hors du bloc"
    );
}

#[test]
fn the_manifest_keeps_added_minus_removed() {
    let records = vec![version_edit(9, &[1, 2], &[]), version_edit(9, &[3], &[1])];
    let live = manifest(&records).expect("lisible");
    assert_eq!(live.tables.into_iter().collect::<Vec<_>>(), vec![2, 3]);
    assert_eq!(live.log_number, 9);
}

#[test]
fn a_damaged_table_is_refused_never_a_panic() {
    let dir = scratch("abimee");
    write_db(
        &dir,
        &[version_edit(1, &[2], &[])],
        &[(2, b"pas une table".repeat(5))],
        &[],
    );
    assert!(matches!(read(&dir), Err(ReadError::Corrupt(_))));
    for cut in [0, 10, 47] {
        let mut file = table(&[(b"k", 1, Some(b"v"))]);
        file.truncate(cut);
        std::fs::write(dir.join("000002.ldb"), &file).expect("table");
        assert!(read(&dir).is_err());
    }
    let _ = std::fs::remove_dir_all(&dir);
}
