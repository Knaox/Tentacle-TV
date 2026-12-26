//! De la base de l'app 1.40.1 à celle du moteur : ligne pour ligne, quoi qu'il arrive en route.

use rusqlite::Connection;

use super::kit::{ACCOUNT, Device, Interruption, NOW, as_v11, rows_of, stored_rows};
use crate::offline::engine::db::{setting_set, user_version};
use crate::offline::engine::listing::list_for_user;
use crate::offline::engine::opening::refresh_daily;
use crate::offline::engine::report_queue::{mark_unplayed, pending_reports, queue_report};
use crate::offline::engine::schema::MIGRATIONS;

#[test]
fn every_row_and_every_file_survives_the_climb() {
    let device = Device::of_1_40();
    let (rows, files) = (stored_rows(&device.base()), device.files());
    let (base, report) = device.open().expect("la base s'ouvre");
    assert_eq!((report.found, report.saved), (11, true));
    assert!(!report.climb_deferred && !report.rebuilt);
    assert_eq!(user_version(&base).ok(), Some(12));
    assert_eq!(as_v11(rows_of(&base)), rows);
    assert_eq!(device.files(), files);
    // La copie d'avant est la base d'avant, entière, à son palier.
    let copy = Connection::open(device.beside(".v11")).expect("la copie");
    assert_eq!(user_version(&copy).ok(), Some(11));
    assert_eq!(rows_of(&copy), rows);
}

#[test]
fn opening_again_climbs_nothing_and_rewrites_nothing() {
    let device = Device::of_1_40();
    drop(device.open().expect("la base s'ouvre"));
    let rows = stored_rows(&device.base());
    let (base, report) = device.open().expect("la base se rouvre");
    assert_eq!((report.found, report.saved, report.rebuilt), (12, false, false));
    assert_eq!(rows_of(&base), rows);
    drop(base);
    assert_eq!(
        device.names(),
        ["media", "meta", "tentacle-offline.db", "tentacle-offline.db.v11"]
    );
}

#[test]
fn a_new_device_gets_a_new_base_without_a_copy() {
    let device = Device::empty();
    let (base, report) = device.open().expect("une base neuve");
    assert_eq!((report.found, report.saved, report.rebuilt), (0, false, false));
    assert_eq!(user_version(&base).ok(), Some(12));
    drop(base);
    assert_eq!(device.names(), ["tentacle-offline.db"]);
}

/// L'app tuée n'importe où pendant la montée : la prochaine ouverture rend la même base.
#[test]
fn an_app_killed_while_climbing_starts_again_from_where_it_was() {
    let killed: [Interruption; 3] = [
        ("pendant la copie", |device| {
            std::fs::write(device.beside(".v11.copying"), b"moitie de copie").expect("écrit");
        }),
        ("après la copie, avant le palier", |device| {
            std::fs::copy(device.base(), device.beside(".v11")).expect("copié");
        }),
        ("palier entré, numéro resté en arrière (l'ancien moteur)", |device| {
            let base = Connection::open(device.base()).expect("la base");
            base.execute_batch(MIGRATIONS[11]).expect("le palier");
        }),
    ];
    for (when, kill) in killed {
        let device = Device::of_1_40();
        let (rows, files) = (stored_rows(&device.base()), device.files());
        kill(&device);
        let (base, _) = device.open().unwrap_or_else(|failure| panic!("{when} : {failure:?}"));
        assert_eq!(user_version(&base).ok(), Some(12), "{when}");
        assert_eq!(as_v11(rows_of(&base)), rows, "{when}");
        assert_eq!(device.files(), files, "{when}");
    }
}

/// Pas de place pour la copie : on ne monte pas, et tout se lit et s'écrit comme avant.
#[test]
fn without_room_for_a_copy_the_base_stays_as_it_is_and_still_works() {
    let device = Device::of_1_40();
    let rows = stored_rows(&device.base());
    // Un dossier à la place du fichier de travail : la copie ne peut pas s'écrire.
    let blocked = device.beside(".v11.copying");
    std::fs::create_dir(&blocked).expect("bloqué");
    let (base, report) = device.open().expect("la base s'ouvre quand même");
    assert!(report.climb_deferred && !report.saved);
    assert_eq!(user_version(&base).ok(), Some(11));
    assert_eq!(rows_of(&base), rows);

    // Deux films et un épisode ; la musique a sa liste.
    assert_eq!(list_for_user(&base, ACCOUNT).expect("la liste").len(), 3);
    queue_report(&base, ACCOUNT, "film", 40, false, false, NOW).expect("un rapport");
    mark_unplayed(&base, ACCOUNT, "episode", NOW).expect("un non vu, en local");
    let pending = pending_reports(&base, ACCOUNT).expect("la file");
    assert_eq!(pending.len(), 1);
    assert_eq!((pending[0].position_ticks, pending[0].unplayed), (40, false));
    let rows = rows_of(&base);
    drop(base);

    // La place revenue, la montée se fait, avec ce qui s'est écrit entre-temps.
    std::fs::remove_dir(&blocked).expect("débloqué");
    let (base, report) = device.open().expect("la base s'ouvre");
    assert!(report.saved && !report.climb_deferred);
    assert_eq!(as_v11(rows_of(&base)), rows);
}

/// Retour à l'app d'avant : elle écrit dans la base montée, et rien n'en est perdu au retour ici.
#[test]
fn the_previous_app_writes_in_the_climbed_base_and_nothing_is_lost() {
    let device = Device::of_1_40();
    drop(device.open().expect("la base monte"));
    let base = Connection::open(device.base()).expect("l'app d'avant l'ouvre");
    // `core/playback.ts` et `core/store.ts` de la 1.40.1, à la lettre.
    base.execute_batch(
        "INSERT INTO report_queue (jellyfin_user_id, item_id, position_ticks, played, occurred_at_utc)
           VALUES ('compte-1', 'film', 50, 0, 1700000000009);
         UPDATE files SET status = 'queued', paused_by_user = 0 WHERE id = 3;",
    )
    .expect("elle écrit");
    drop(base);
    let rows = stored_rows(&device.base());
    let (base, report) = device.open().expect("retour ici");
    assert_eq!((report.found, report.saved), (12, false));
    assert_eq!(rows_of(&base), rows);
    assert_eq!(pending_reports(&base, ACCOUNT).expect("la file")[0].position_ticks, 50);
}

#[test]
fn the_daily_copy_is_made_once_a_day() {
    let device = Device::of_1_40();
    let (base, _) = device.open().expect("la base s'ouvre");
    let now = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("l'heure")
            .as_millis(),
    )
    .expect("une heure");
    refresh_daily(&device.base(), &base, now);
    assert_eq!(stored_rows(&device.beside(".safe")), rows_of(&base));
    setting_set(&base, "wifi_only", "1").expect("un réglage");
    refresh_daily(&device.base(), &base, now + 1_000);
    assert_ne!(
        stored_rows(&device.beside(".safe")),
        rows_of(&base),
        "pas deux fois le même jour"
    );
    refresh_daily(&device.base(), &base, now + 25 * 60 * 60 * 1_000);
    assert_eq!(stored_rows(&device.beside(".safe")), rows_of(&base));
}
