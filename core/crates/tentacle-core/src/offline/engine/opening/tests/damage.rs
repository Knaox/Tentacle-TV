//! Une base abîmée : ce qui s'y lit revient, ce qui ne s'y lit plus se retrouve ailleurs, et l'abîmée
//! reste à côté.

use std::io::{Seek, SeekFrom, Write};

use rusqlite::Connection;

use super::kit::{ACCOUNT, Device, Interruption, NOW, as_v11, rows_of, stored_rows};
use crate::offline::engine::listing::list_for_user;
use crate::offline::engine::opening::{OpenFailure, refresh_daily};

/// Écrit n'importe quoi sur `length` octets de la base.
fn scribble(device: &Device, at: u64, length: usize) {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .open(device.base())
        .expect("la base");
    file.seek(SeekFrom::Start(at)).expect("la place");
    file.write_all(&vec![0xA5; length]).expect("les dégâts");
}

/// La page racine d'une table.
fn root_page(device: &Device, table: &str) -> u64 {
    let base = Connection::open(device.base()).expect("la base");
    let page: i64 = base
        .query_row("SELECT rootpage FROM sqlite_master WHERE name = ?", [table], |row| {
            row.get(0)
        })
        .expect("la table");
    let size: i64 = base
        .query_row("PRAGMA page_size", [], |row| row.get(0))
        .expect("la page");
    u64::try_from((page - 1) * size).expect("une place")
}

fn titles(base: &Connection) -> Vec<(String, Option<String>, String)> {
    let mut titles: Vec<_> = list_for_user(base, ACCOUNT)
        .expect("la liste")
        .into_iter()
        .map(|entry| (entry.file.item_id, entry.title, entry.file.status.as_str().to_owned()))
        .collect();
    titles.sort();
    titles
}

#[test]
fn a_damaged_page_costs_its_rows_only_and_the_damaged_base_is_kept() {
    let device = Device::of_1_40();
    let (rows, files) = (stored_rows(&device.base()), device.files());
    // La file des rapports, la plus longue : ni un titre ni une progression.
    scribble(&device, root_page(&device, "report_queue"), 4_096);
    let (base, report) = device.open().expect("la base est refaite");
    assert!(report.rebuilt);
    let after = as_v11(rows_of(&base));
    for table in [
        "files",
        "claims",
        "item_meta",
        "playback_state",
        "music_meta",
        "music_collections",
        "settings",
        "session_cache",
    ] {
        assert_eq!(after[table], rows[table], "{table}");
    }
    assert_eq!(device.files(), files);
    drop(base);
    assert!(
        device.names().contains(&format!("tentacle-offline.db.damaged-{NOW}")),
        "{:?}",
        device.names()
    );
}

/// Un index faux ne coûte rien : toutes les lignes se lisent.
#[test]
fn a_damaged_index_costs_nothing() {
    let device = Device::of_1_40();
    let rows = stored_rows(&device.base());
    scribble(&device, root_page(&device, "report_queue_pending"), 4_096);
    let (base, report) = device.open().expect("la base est refaite");
    assert!(report.rebuilt);
    assert_eq!(as_v11(rows_of(&base)), rows);
}

/// La table des titres illisible : ils reviennent de la copie du jour, la progression comprise.
#[test]
fn lost_titles_come_back_from_the_daily_copy() {
    let device = Device::of_1_40();
    let (base, _) = device.open().expect("la base s'ouvre");
    refresh_daily(&device.base(), &base, NOW);
    let before = titles(&base);
    drop(base);
    // Un titre retiré depuis la copie : ses fichiers sont partis, il ne revient pas.
    std::fs::remove_dir_all(device.base().with_file_name("media").join("enroute")).expect("retiré");
    scribble(&device, root_page(&device, "files"), 4_096);
    let (base, report) = device.open().expect("la base est refaite");
    assert!(report.rebuilt);
    let expected: Vec<_> = before.into_iter().filter(|(id, ..)| id != "enroute").collect();
    assert_eq!(titles(&base), expected);
    let played: i64 = base
        .query_row(
            "SELECT position_ticks FROM playback_state WHERE item_id = 'film' AND jellyfin_user_id = 'compte-1'",
            [],
            |row| row.get(0),
        )
        .expect("la progression");
    assert_eq!(played, 36_000_000_000);
}

/// Rien ne se lit et aucune copie : les films et les épisodes se retrouvent sur le disque.
#[test]
fn without_any_copy_films_and_episodes_come_back_from_the_disk() {
    let device = Device::of_1_40();
    let files = device.files();
    std::fs::write(device.base(), vec![0x5A; 65_536]).expect("plus une base");
    let (base, report) = device.open().expect("la base est refaite");
    assert!(report.rebuilt);
    let complete = "complete".to_owned();
    assert_eq!(
        titles(&base),
        [
            ("episode".to_owned(), Some("L'episode".to_owned()), complete.clone()),
            ("film".to_owned(), Some("Le Film".to_owned()), complete),
        ]
    );
    assert_eq!(device.files(), files, "aucun fichier ne part, même sans sa ligne");
}

/// Sans compte lisible, rien n'est attribué, et rien n'est effacé.
#[test]
fn without_an_account_nothing_is_claimed_and_nothing_is_deleted() {
    let device = Device::of_1_40();
    let files = device.files();
    std::fs::write(device.base(), b"").expect("vidée");
    std::fs::write(device.beside(".v11"), b"copie illisible").expect("une copie abîmée aussi");
    let (base, _) = device.open_for(None).expect("une base s'ouvre");
    assert!(titles(&base).is_empty());
    assert_eq!(device.files(), files);
}

/// L'app tuée pendant la réparation : ni moitié de base, ni base perdue.
#[test]
fn an_app_killed_while_repairing_finishes_at_the_next_opening() {
    let killed: [Interruption; 3] = [
        ("en construisant", |device| {
            std::fs::write(device.beside(".rebuilding"), b"moitie de base").expect("écrit");
        }),
        ("refaite, l'abîmée encore en place", |device| {
            let good = Device::of_1_40();
            drop(good.open().expect("une base saine"));
            std::fs::copy(good.base(), device.beside(".rebuilt")).expect("prête");
        }),
        ("l'abîmée mise de côté, la neuve sans son nom", |device| {
            let good = Device::of_1_40();
            drop(good.open().expect("une base saine"));
            std::fs::copy(good.base(), device.beside(".rebuilt")).expect("prête");
            std::fs::rename(device.base(), device.beside(".damaged-1")).expect("mise de côté");
        }),
    ];
    for (when, kill) in killed {
        let device = Device::of_1_40();
        scribble(&device, root_page(&device, "report_queue"), 4_096);
        kill(&device);
        let (base, _) = device.open().unwrap_or_else(|failure| panic!("{when} : {failure:?}"));
        assert_eq!(titles(&base).len(), 3, "{when}");
        drop(base);
        let names = device.names();
        assert!(
            names.iter().any(|name| name.contains(".damaged-")),
            "{when} : {names:?}"
        );
        assert!(
            !names
                .iter()
                .any(|name| name.ends_with(".rebuilt") || name.ends_with(".rebuilding")),
            "{when} : {names:?}"
        );
    }
}

/// Un disque qui lâche : les bases mises de côté ne s'empilent pas sans fin.
#[test]
fn only_the_last_damaged_bases_are_kept() {
    let device = Device::of_1_40();
    for old in 1..=5 {
        device.write(&format!("tentacle-offline.db.damaged-{old}"), b"abimee");
        device.write(&format!("tentacle-offline.db.damaged-{old}-wal"), b"journal");
    }
    scribble(&device, root_page(&device, "report_queue"), 4_096);
    drop(device.open().expect("la base est refaite"));
    let aside: Vec<String> = device
        .names()
        .into_iter()
        .filter(|name| name.contains(".damaged-") && !name.ends_with("-wal") && !name.ends_with("-shm"))
        .collect();
    let named = |at: i64| format!("tentacle-offline.db.damaged-{at}");
    assert_eq!(aside.len(), 3, "{aside:?}");
    assert!([4, 5, NOW].iter().all(|at| aside.contains(&named(*at))), "{aside:?}");
    assert!(!device.names().contains(&"tentacle-offline.db.damaged-1-wal".to_owned()));
}

/// Une base qui refuse sans être abîmée reste où elle est.
#[test]
fn a_locked_base_is_not_a_damaged_base() {
    let device = Device::of_1_40();
    let holder = Connection::open(device.base()).expect("un autre la tient");
    holder
        .execute_batch("PRAGMA locking_mode = EXCLUSIVE; BEGIN IMMEDIATE; DELETE FROM settings WHERE 0;")
        .expect("verrouillée");
    let reply = device.open().map(|(_, report)| report);
    assert_eq!(reply, Err(OpenFailure::Storage));
    drop(holder);
    assert!(!device.names().iter().any(|name| name.contains(".damaged-")));
    assert!(device.open().is_ok());
}
