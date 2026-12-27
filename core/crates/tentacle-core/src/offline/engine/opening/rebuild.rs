//! REFAIRE une base abîmée : ce qui s'y lit encore, puis la copie la plus fraîche, puis le disque.
//!
//! La base neuve se construit à part et ne prend la place de l'ancienne qu'une fois entière ; l'ancienne
//! est mise de côté (`<base>.damaged-<heure>`), les trois dernières gardées. Tuée au milieu, l'app
//! recommence, ou finit le renommage qui restait (`finish_interrupted`).

use std::collections::BTreeSet;
use std::path::Path;

use rusqlite::Connection;

use super::{COMPANIONS, Fault, OpenFailure, OpenPlace, backup, discard, disk_rows, salvage, sibling, verify};
use crate::offline::engine::db;
use crate::offline::engine::files::Volume;
use crate::offline::engine::profile_merge;

/// En construction : à jeter si l'app est tuée.
const WORKING: &str = ".rebuilding";
/// Entière, en attente de sa place.
const READY: &str = ".rebuilt";
/// Mise de côté.
const DAMAGED: &str = ".damaged-";
/// Un disque qui lâche abîmerait une base par jour : les copies d'avant ont déjà donné ce qu'elles avaient.
const DAMAGED_KEPT: usize = 3;

pub(super) fn rebuild(path: &Path, place: &OpenPlace<'_>) -> Result<(), OpenFailure> {
    let working = sibling(path, WORKING);
    discard(&working);
    if let Err(error) = build(path, &working, place) {
        discard(&working);
        return Err(OpenFailure::from(Fault::from(error)));
    }
    std::fs::rename(&working, sibling(path, READY)).map_err(|_| OpenFailure::Storage)?;
    finish_interrupted(path, place.now_ms);
    Ok(())
}

fn build(path: &Path, working: &Path, place: &OpenPlace<'_>) -> Result<(), rusqlite::Error> {
    let fresh = Connection::open(working)?;
    fresh.pragma_update(None, "journal_mode", "DELETE")?;
    db::migrate(&fresh)?;
    fresh.pragma_update(None, "foreign_keys", false)?;
    let whole = db::transaction(&fresh, || salvage::copy_readable(path, &fresh))?;
    if !whole {
        // Ce que la base abîmée n'a pas rendu : la copie du jour, puis les fichiers eux-mêmes.
        for copy in backup::copies(path) {
            let items = still_on_disk(working, &copy, place.volume);
            // Une copie illisible n'empêche pas de se servir de la suivante.
            let _ = profile_merge::merge(working, &copy, &items);
        }
        if let Some(account) = place.account {
            db::transaction(&fresh, || {
                disk_rows::add_missing(&fresh, place.volume, account, place.now_ms)
            })?;
        }
    }
    fresh.pragma_update(None, "journal_mode", "DELETE")?;
    verify(&fresh).map_err(|_| rusqlite::Error::InvalidQuery)?;
    fresh.close().map_err(|(_, error)| error)
}

/// Les titres de la copie dont le média est toujours là, entier ou en route : ceux qu'on a retirés depuis
/// ne reviennent pas.
fn still_on_disk(target: &Path, copy: &Path, volume: &Volume) -> BTreeSet<String> {
    profile_merge::candidate_items(target, copy)
        .unwrap_or_default()
        .into_iter()
        .filter(|item_id| {
            let dir = volume.files.join(&[&volume.root, "media", item_id]);
            !volume.files.list_files(&dir).is_empty()
        })
        .collect()
}

/// Une base refaite et entière attend sa place : l'ancienne est mise de côté, elle prend son nom. Rien à
/// finir : rien.
pub(super) fn finish_interrupted(path: &Path, now_ms: i64) {
    let ready = sibling(path, READY);
    if !ready.exists() {
        return;
    }
    if path.exists() && std::fs::rename(path, sibling(path, &format!("{DAMAGED}{now_ms}"))).is_err() {
        return;
    }
    for companion in COMPANIONS {
        // Le journal de l'ancienne base ne doit pas s'appliquer à la neuve.
        let left = sibling(path, companion);
        if left.exists() {
            let _ = std::fs::rename(&left, sibling(path, &format!("{DAMAGED}{now_ms}{companion}")));
        }
    }
    if std::fs::rename(&ready, path).is_ok() {
        forget_old(path);
    }
}

/// Efface les bases mises de côté les plus anciennes, avec leur journal.
fn forget_old(path: &Path) {
    let prefix = sibling(path, DAMAGED);
    let Some((dir, prefix)) = path.parent().zip(prefix.file_name().and_then(|name| name.to_str())) else {
        return;
    };
    let mut aside: Vec<i64> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.strip_prefix(prefix)?.parse().ok())
        .collect();
    aside.sort_unstable_by(|one, other| other.cmp(one));
    for old in aside.into_iter().skip(DAMAGED_KEPT) {
        discard(&sibling(path, &format!("{DAMAGED}{old}")));
    }
}
