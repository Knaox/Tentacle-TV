//! Les images telles que le serveur les a ENVOYÉES, gardées sur le disque : une affiche déjà vue ne le redemande plus,
//! ni au retour, ni au lancement d'après, ni à une autre taille d'affichage. `spill.rs` garde les pixels décodés, un
//! mégaoctet l'affiche en 4K : deux cent cinquante suffisent à l'emplir. Les octets reçus en pèsent quarante Kio.
//!
//! - Seulement ce qui ne CHANGE pas sous la même adresse : une image de Jellyfin ou une pochette de Tentacle qui porte sa
//!   version (`tag=`), une image de TMDB. Le reste repart au serveur, comme avant — l'image d'une extension surtout : elle
//!   peut en rendre une autre à chaque compte sous la même adresse.
//! - Une image de Jellyfin se reconnaît d'où qu'elle vienne : par le serveur Tentacle, ou par Jellyfin en direct dès qu'il
//!   est joint. Sans quoi chaque affiche du lancement se téléchargeait deux fois. Les autres portent leur serveur.
//! - L'image d'un compte porte ce compte : personne ne lit la photo d'un autre. Le jeton n'entre pas dans le nom du
//!   fichier — il change à chaque connexion, l'image non —, et rien ne l'écrit.
//! - Borné : `MOST` octets, jamais plus d'un cinquantième de la place libre du disque ; les moins relues partent.
//! - Ce n'est qu'un cache : écrit hors du fil de l'interface, un refus (disque plein) ne se voit pas.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

use super::{diagnose, spill, types::key_of};

/// Quatre cents mégaoctets : une dizaine de milliers d'affiches.
const MOST: u64 = 400 * 1024 * 1024;
/// La part de la place libre qu'il peut prendre.
const SHARE: u64 = 50;
/// Relue, elle est « récente » pour le tri : une fois par jour suffit, sans écrire à chaque affiche.
const TOUCHED: Duration = Duration::from_secs(24 * 60 * 60);

static HOME: OnceLock<(PathBuf, u64)> = OnceLock::new();
static WRITTEN: AtomicU64 = AtomicU64::new(0);

/// PUR : ce qu'il peut occuper, sur un disque où il reste `free` octets (`None` : on ne sait pas).
fn budget(free: Option<u64>) -> u64 {
    free.map_or(MOST, |free| (free / SHARE).min(MOST))
}

/// Pose le dossier (une fois, au lancement), et le ramène sous son budget.
pub(super) fn set_dir(dir: PathBuf, free: Option<u64>) {
    let budget = budget(free);
    if fs::create_dir_all(&dir).is_ok() && HOME.set((dir.clone(), budget)).is_ok() {
        std::thread::spawn(move || spill::prune(&dir, budget));
    }
}

/// Le dossier posé.
pub(super) fn dir() -> Option<&'static Path> {
    HOME.get().map(|(dir, _)| dir.as_path())
}

/// PUR : la part d'une adresse que Jellyfin nomme, la même par le serveur Tentacle et en direct : `/Items/<id>/Images/…`.
fn of_jellyfin(path: &str) -> Option<&str> {
    ["/Items/", "/Users/"].iter().find_map(|root| {
        let named = &path[path.find(root)?..];
        named.contains("/Images/").then_some(named)
    })
}

/// PUR : l'adresse sans son jeton, si l'image qu'elle nomme ne peut pas changer.
fn lasting(url: &str) -> Option<String> {
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let named = |param: &&str, name: &str| {
        param
            .split_once('=')
            .is_some_and(|(key, value)| key.eq_ignore_ascii_case(name) && !value.is_empty())
    };
    let secret = |param: &&str| {
        ["api_key", "apikey", "token", "access_token"]
            .iter()
            .any(|name| named(param, name))
    };
    let versioned = query.split('&').any(|param| named(&param, "tag"));
    let jellyfin = of_jellyfin(path).filter(|_| !path.contains("/api/plugins/"));
    let ours = jellyfin.is_some() || path.contains("/api/music/artwork/");
    if !(versioned && ours) && !path.starts_with("https://image.tmdb.org/t/p/") {
        return None;
    }
    let path = jellyfin.unwrap_or(path);
    let query: Vec<&str> = query
        .split('&')
        .filter(|param| !param.is_empty() && !secret(param))
        .collect();
    Some(format!("{path}?{}", query.join("&")))
}

fn path_of(url: &str) -> Option<PathBuf> {
    let (dir, _) = HOME.get()?;
    Some(dir.join(format!("{:016x}.img", key_of(&lasting(url)?))))
}

/// Les octets gardés de cette adresse. Un fichier qui n'est pas une image part.
pub(super) async fn read(url: &str) -> Option<Arc<[u8]>> {
    let path = path_of(url)?;
    smol::unblock(move || read_file(&path)).await
}

fn read_file(path: &Path) -> Option<Arc<[u8]>> {
    let bytes = fs::read(path).ok()?;
    if !diagnose::decodable(&bytes) {
        let _ = fs::remove_file(path);
        return None;
    }
    let read_at = fs::metadata(path).and_then(|meta| meta.modified()).ok();
    if read_at.is_none_or(|at| at.elapsed().is_ok_and(|age| age > TOUCHED)) {
        let file = fs::File::options().append(true).open(path);
        let _ = file.and_then(|file| file.set_modified(SystemTime::now()));
    }
    Some(bytes.into())
}

/// Garde ces octets, sans rien retenir. À côté puis renommé : jamais une moitié d'image sous le bon nom.
pub(super) fn write(url: &str, bytes: &Arc<[u8]>) {
    let (Some(path), Some((dir, budget))) = (path_of(url), HOME.get()) else {
        return;
    };
    let bytes = bytes.clone();
    smol::spawn(smol::unblock(move || {
        let partial = path.with_extension("part");
        if fs::write(&partial, &bytes)
            .and_then(|()| fs::rename(&partial, &path))
            .is_err()
        {
            let _ = fs::remove_file(&partial);
            return;
        }
        let length = bytes.len() as u64;
        if WRITTEN.fetch_add(length, Ordering::Relaxed) + length > budget / 8 {
            WRITTEN.store(0, Ordering::Relaxed);
            spill::prune(dir, *budget);
        }
    }))
    .detach();
}

/// Ces octets ne se sont pas décodés : le prochain essai les redemande.
pub(super) fn forget(url: &str) {
    if let Some(path) = path_of(url) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;
