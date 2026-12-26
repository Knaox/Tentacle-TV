//! Les COPIES de la base, rangées à côté d'elle.
//!
//! - `<base>.v11` : la base telle qu'elle était avant de monter ; gardée pour toujours ;
//! - `<base>.safe` : la copie du jour d'une base saine, dont part la réparation d'une base abîmée.
//!
//! Une copie s'écrit sous un nom de travail, se contrôle, puis prend son nom d'un renommage : une app
//! tuée au milieu ne laisse jamais une moitié de copie sous le nom d'une bonne.

use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;
use rusqlite::backup::Backup;

use super::{Fault, OpenFailure, discard, sibling, verify};
use crate::offline::engine::files::{FsError, classify};
use crate::offline::engine::schema::{READABLE_VERSION, SCHEMA_VERSION};

const SAFE: &str = ".safe";
const WORKING: &str = ".copying";
const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

fn copy_failure(error: rusqlite::Error) -> OpenFailure {
    match Fault::from(error) {
        Fault::Full => OpenFailure::DiskFull,
        _ => OpenFailure::Storage,
    }
}

/// Copie la base ouverte vers `target`, WAL compris.
fn copy_to(base: &Connection, target: &Path) -> Result<(), OpenFailure> {
    let working = sibling(target, WORKING);
    discard(&working);
    let copied = (|| -> Result<(), rusqlite::Error> {
        let mut copy = Connection::open(&working)?;
        Backup::new(base, &mut copy)?.run_to_completion(std::ffi::c_int::MAX, Duration::ZERO, None)?;
        // Un seul fichier à déplacer : la copie ne garde pas le mode WAL de la base.
        copy.pragma_update(None, "journal_mode", "DELETE")?;
        verify(&copy).map_err(|_| rusqlite::Error::InvalidQuery)?;
        copy.close().map_err(|(_, error)| error)
    })();
    let moved = copied.map_err(copy_failure).and_then(|()| {
        std::fs::rename(&working, target).map_err(|error| match classify(&error) {
            FsError::DiskFull => OpenFailure::DiskFull,
            _ => OpenFailure::Storage,
        })
    });
    if moved.is_err() {
        discard(&working);
    }
    moved
}

/// La copie d'avant la montée, sous le numéro du palier quitté.
pub(super) fn before_climb(path: &Path, base: &Connection, version: i64) -> Result<(), OpenFailure> {
    copy_to(base, &sibling(path, &format!(".v{version}")))
}

/// Refait la copie du jour si celle qu'on a est d'hier. Au mieux : une copie qui échoue ne dérange rien,
/// la précédente reste.
pub fn refresh_daily(path: &Path, base: &Connection, now_ms: i64) {
    let target = sibling(path, SAFE);
    if age_ms(&target, now_ms).is_some_and(|age| (0..DAY_MS).contains(&age)) {
        return;
    }
    // Une base qui s'est abîmée depuis l'ouverture ne remplace pas une bonne copie.
    if verify(base).is_ok() {
        let _ = copy_to(base, &target);
    }
}

fn age_ms(path: &Path, now_ms: i64) -> Option<i64> {
    let written = std::fs::metadata(path).ok()?.modified().ok()?;
    let since = written.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(now_ms - i64::try_from(since.as_millis()).ok()?)
}

/// Les copies d'où une base se refait, la plus fraîche d'abord.
pub(super) fn copies(path: &Path) -> Vec<std::path::PathBuf> {
    std::iter::once(sibling(path, SAFE))
        .chain(
            (READABLE_VERSION..SCHEMA_VERSION)
                .rev()
                .map(|version| sibling(path, &format!(".v{version}"))),
        )
        .filter(|copy| copy.exists())
        .collect()
}

pub(super) fn any_copy(path: &Path) -> bool {
    !copies(path).is_empty()
}
