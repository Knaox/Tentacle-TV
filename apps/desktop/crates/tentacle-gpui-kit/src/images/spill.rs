//! Le cache DISQUE des images DÉCODÉES (I-7) : chaque image, une fois décodée à sa taille
//! d'affichage, est aussi écrite sur le disque, pixels bruts. Une image qui ne sert plus quitte donc
//! la mémoire (et la carte graphique) sans regret : revenue à l'approche de l'écran, elle est RELUE
//! (une affiche : ~0,5 Mo, quelques dixièmes de milliseconde) — ni réseau, ni décodage. Le rôle du
//! cache d'images décodées de Chromium, mais hors de l'empreinte : les pages du disque ne comptent
//! pas dans la colonne « Mémoire » du Moniteur d'activité.
//!
//! - Une image par fichier, nommée par l'empreinte de son adresse de cache (taille de décodage,
//!   mode, flou, case comprise) : `<dossier>/<clé>.px` = largeur, hauteur (u32 LE), puis BGRA.
//! - Borné en OCTETS (`TENTACLE_IMAGE_DISK_MB`, 256 Mo) : au-delà, les plus anciens (date de
//!   dernière lecture) partent. Rien de plus qu'un cache : un fichier illisible est supprimé.
//! - Le dossier est posé par la coquille (`set_dir`, sous le dossier de données) ; sans lui (essais),
//!   rien n'est écrit.
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use gpui::RenderImage;
use image::Frame;
use smallvec::SmallVec;

use super::types::key_of;

static DIR: OnceLock<PathBuf> = OnceLock::new();
/// Octets écrits depuis le dernier tri (le tri relit le dossier : pas à chaque écriture).
static WRITTEN: AtomicU64 = AtomicU64::new(0);
const HEADER: usize = 8;

fn budget() -> u64 {
    std::env::var("TENTACLE_IMAGE_DISK_MB")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(256)
        * 1024
        * 1024
}

/// Pose le dossier du cache (une fois, au lancement) et le ramène sous son budget.
pub fn set_dir(dir: PathBuf) {
    if fs::create_dir_all(&dir).is_ok() && DIR.set(dir.clone()).is_ok() {
        std::thread::spawn(move || prune(&dir, budget()));
    }
}

fn path_of(uri: &str) -> Option<PathBuf> {
    DIR.get().map(|dir| dir.join(format!("{:016x}.px", key_of(uri))))
}

/// Le dossier posé.
pub(super) fn dir() -> Option<&'static Path> {
    DIR.get().map(PathBuf::as_path)
}

/// L'image de cette adresse est-elle sur le disque ?
pub(super) fn holds(uri: &str) -> bool {
    path_of(uri).is_some_and(|path| path.is_file())
}

/// L'image de cette clé dans ce dossier (le lancement, avant que le dossier ne soit posé).
pub(super) fn read_key(dir: &Path, key: u64) -> Option<Arc<RenderImage>> {
    read_file(&dir.join(format!("{key:016x}.px")))
}

/// L'image de cette adresse, si elle est sur le disque (lecture HORS du fil de l'interface).
pub(super) async fn read(uri: &str) -> Option<Arc<RenderImage>> {
    let path = path_of(uri)?;
    smol::unblock(move || read_file(&path)).await
}

fn read_file(path: &Path) -> Option<Arc<RenderImage>> {
    let image = open_pixels(path)?;
    match &image {
        // Lue : elle est « récente » pour le tri.
        Some(_) => {
            let _ = fs::File::options()
                .append(true)
                .open(path)
                .and_then(|file| file.set_modified(std::time::SystemTime::now()));
        }
        None => {
            let _ = fs::remove_file(path);
        }
    }
    image.map(|buffer| {
        let frames: SmallVec<[Frame; 1]> = SmallVec::from_buf([Frame::new(buffer)]);
        Arc::new(RenderImage::new(frames))
    })
}

/// Le fichier ouvert et lu ; `None` : il n'y en a pas. `Some(None)` : il est illisible.
fn open_pixels(path: &Path) -> Option<Option<image::RgbaImage>> {
    let file = fs::File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    Some(parse(file, length))
}

/// Le fichier → les pixels (BGRA, tels qu'écrits) ; `None` s'il est tronqué ou incohérent. L'en-tête se lit
/// à part : les pixels vont droit dans leur tampon, sans copie (un fond d'écran entier en fait 20 Mo).
pub(super) fn parse(mut file: impl Read, total: u64) -> Option<image::RgbaImage> {
    let mut head = [0_u8; HEADER];
    file.read_exact(&mut head).ok()?;
    let width = u32::from_le_bytes(head[..4].try_into().ok()?);
    let height = u32::from_le_bytes(head[4..].try_into().ok()?);
    let length = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if width == 0 || height == 0 || total != (HEADER + length) as u64 {
        return None;
    }
    let mut pixels = Vec::with_capacity(length);
    file.take(length as u64).read_to_end(&mut pixels).ok()?;
    image::RgbaImage::from_raw(width, height, pixels)
}

/// Les octets d'un fichier pour ces pixels.
pub(super) fn encode(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER + pixels.len());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(pixels);
    out
}

/// Écrit l'image décodée (hors du fil de l'interface, sans attendre) ; une image animée n'y va pas.
pub(super) fn write(uri: &str, image: &Arc<RenderImage>) {
    let Some(path) = path_of(uri) else { return };
    if image.frame_count() != 1 || path.exists() {
        return;
    }
    let image = image.clone();
    smol::spawn(smol::unblock(move || {
        let size = image.size(0);
        let Some(pixels) = image.as_bytes(0) else { return };
        let bytes = encode(size.width.0 as u32, size.height.0 as u32, pixels);
        drop(image);
        // Écrit à côté puis renommé : jamais un fichier à moitié écrit sous le bon nom.
        let partial = path.with_extension("part");
        if fs::write(&partial, &bytes).is_ok() && fs::rename(&partial, &path).is_ok() {
            let written = WRITTEN.fetch_add(bytes.len() as u64, Ordering::Relaxed) + bytes.len() as u64;
            if written > budget() / 8
                && let Some(dir) = path.parent()
            {
                WRITTEN.store(0, Ordering::Relaxed);
                prune(dir, budget());
            }
        }
    }))
    .detach();
}

/// Ramène le dossier sous `budget` octets : les fichiers lus le moins récemment partent d'abord.
pub(super) fn prune(dir: &Path, budget: u64) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            meta.is_file().then(|| {
                (
                    meta.modified().unwrap_or(std::time::UNIX_EPOCH),
                    meta.len(),
                    entry.path(),
                )
            })
        })
        .collect();
    let mut total: u64 = files.iter().map(|(_, len, _)| len).sum();
    if total <= budget {
        return;
    }
    files.sort_by_key(|(at, _, _)| *at);
    for (_, len, path) in files {
        if total <= budget {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total -= len;
        }
    }
}

#[cfg(test)]
#[path = "spill_tests.rs"]
mod tests;
