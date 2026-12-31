//! Le système de fichiers, tel que le moteur le voit.
//!
//! Portage du `FileStore` de `core/adapters.ts` (offline-core). Les chemins
//! sont des chaînes OPAQUES pour le moteur : un chemin absolu sur le bureau,
//! une URI `file://` sur le mobile — c'est aussi ce que reçoit le pilote
//! natif du transfert, dont le contrat ne change pas. Le MÉDIA ne passe pas
//! par ici (c'est l'affaire du pilote) : le moteur ne fait que constater,
//! renommer, jeter, et assembler les segments d'un allégé pris en direct.

use std::rc::Rc;

/// Ce que le moteur distingue parmi les échecs du système de fichiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FsError {
    NotFound,
    DiskFull,
    Other,
}

pub type FsResult<T> = Result<T, FsError>;

pub trait FileStore {
    /// Séparateur de composants du magasin.
    fn sep(&self) -> &str;
    fn join(&self, parts: &[&str]) -> String;
    fn dirname(&self, target: &str) -> String;
    fn exists(&self, target: &str) -> bool;
    /// Taille d'un FICHIER ; `None` s'il est absent ou si c'est un dossier.
    fn size(&self, target: &str) -> Option<i64>;
    /// Crée le dossier et ses parents ; déjà là = pas une erreur.
    fn mkdirp(&self, dir: &str) -> FsResult<()>;
    fn write_bytes(&self, target: &str, bytes: &[u8]) -> FsResult<()>;
    /// Ajoute à la fin du fichier (créé au besoin) — l'assemblage des segments.
    fn append_bytes(&self, target: &str, bytes: &[u8]) -> FsResult<()>;
    fn read_bytes(&self, target: &str) -> FsResult<Vec<u8>>;
    /// Un morceau du fichier, plus court si la fin arrive avant : l'index d'un film, jamais le film entier.
    fn read_at(&self, target: &str, offset: u64, length: usize) -> FsResult<Vec<u8>>;
    /// Récrit quelques octets en place, sans toucher au reste.
    fn write_at(&self, target: &str, offset: u64, bytes: &[u8]) -> FsResult<()>;
    /// Supprime un fichier ; absent = pas une erreur.
    fn remove(&self, target: &str) -> FsResult<()>;
    /// Supprime un dossier et tout ce qu'il contient ; absent = pas une erreur.
    fn remove_tree(&self, dir: &str) -> FsResult<()>;
    /// Sur le même volume — c'est ce qui rend la promotion du `.part` atomique.
    fn rename(&self, from: &str, to: &str) -> FsResult<()>;
    /// Noms simples des FICHIERS d'un dossier ; dossier absent → vide.
    fn list_files(&self, dir: &str) -> Vec<String>;
    /// Noms simples des DOSSIERS d'un dossier ; un magasin qui ne sait pas les énumérer → vide.
    fn list_dirs(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

/// Une racine ET la façon d'y toucher.
#[derive(Clone)]
pub struct Volume {
    pub files: Rc<dyn FileStore>,
    /// Racine de stockage, SANS séparateur final.
    pub root: String,
}

/// Le disque réel, par `std::fs`. Une URI `file://` est acceptée telle que le
/// mobile la donne : son chemin est décodé pour toucher le disque, la chaîne
/// reste opaque pour le reste du moteur.
pub struct StdFiles;

/// Le chemin réel d'une cible : `file://…` décodé, sinon la cible elle-même.
pub fn real_path(target: &str) -> std::path::PathBuf {
    let Some(encoded) = target.strip_prefix("file://") else {
        return std::path::PathBuf::from(target);
    };
    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = bytes
            .get(index + 1..index + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok());
        match (bytes[index], hex.and_then(|pair| u8::from_str_radix(pair, 16).ok())) {
            (b'%', Some(byte)) => {
                decoded.push(byte);
                index += 3;
            }
            (byte, _) => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    std::path::PathBuf::from(String::from_utf8_lossy(&decoded).into_owned())
}

/// Assemble des composants par `/`, sans jamais doubler le séparateur.
pub fn slash_join(parts: &[&str]) -> String {
    let mut joined = String::new();
    for part in parts.iter().filter(|part| !part.is_empty()) {
        if !joined.is_empty() && !joined.ends_with('/') {
            joined.push('/');
        }
        joined.push_str(if joined.is_empty() {
            part
        } else {
            part.trim_start_matches('/')
        });
    }
    joined
}

/// Le dossier qui porte la cible.
pub fn slash_dirname(target: &str) -> String {
    match target.trim_end_matches('/').rfind('/') {
        Some(0) => "/".to_owned(),
        Some(index) => target[..index].to_owned(),
        None => ".".to_owned(),
    }
}

pub(super) fn classify(error: &std::io::Error) -> FsError {
    match error.kind() {
        std::io::ErrorKind::NotFound => FsError::NotFound,
        std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => FsError::DiskFull,
        _ => FsError::Other,
    }
}

/// Absent = pas une erreur.
fn ignore_missing(result: std::io::Result<()>) -> FsResult<()> {
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(classify(&error)),
    }
}

impl FileStore for StdFiles {
    fn sep(&self) -> &str {
        "/"
    }

    fn join(&self, parts: &[&str]) -> String {
        slash_join(parts)
    }

    fn dirname(&self, target: &str) -> String {
        slash_dirname(target)
    }

    fn exists(&self, target: &str) -> bool {
        real_path(target).exists()
    }

    fn size(&self, target: &str) -> Option<i64> {
        let meta = std::fs::metadata(real_path(target)).ok()?;
        meta.is_file().then(|| i64::try_from(meta.len()).unwrap_or(i64::MAX))
    }

    fn mkdirp(&self, dir: &str) -> FsResult<()> {
        std::fs::create_dir_all(real_path(dir)).map_err(|error| classify(&error))
    }

    fn write_bytes(&self, target: &str, bytes: &[u8]) -> FsResult<()> {
        std::fs::write(real_path(target), bytes).map_err(|error| classify(&error))
    }

    fn append_bytes(&self, target: &str, bytes: &[u8]) -> FsResult<()> {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(real_path(target))
            .map_err(|error| classify(&error))?;
        file.write_all(bytes).map_err(|error| classify(&error))
    }

    fn read_bytes(&self, target: &str) -> FsResult<Vec<u8>> {
        std::fs::read(real_path(target)).map_err(|error| classify(&error))
    }

    fn read_at(&self, target: &str, offset: u64, length: usize) -> FsResult<Vec<u8>> {
        use std::io::{Read, Seek, SeekFrom};
        let read = || {
            let mut file = std::fs::File::open(real_path(target))?;
            file.seek(SeekFrom::Start(offset))?;
            let mut bytes = Vec::new();
            file.take(length as u64).read_to_end(&mut bytes)?;
            Ok(bytes)
        };
        read().map_err(|error| classify(&error))
    }

    fn write_at(&self, target: &str, offset: u64, bytes: &[u8]) -> FsResult<()> {
        use std::io::{Seek, SeekFrom, Write};
        let write = || {
            let mut file = std::fs::OpenOptions::new().write(true).open(real_path(target))?;
            file.seek(SeekFrom::Start(offset))?;
            file.write_all(bytes)?;
            file.sync_all()
        };
        write().map_err(|error| classify(&error))
    }

    fn remove(&self, target: &str) -> FsResult<()> {
        ignore_missing(std::fs::remove_file(real_path(target)))
    }

    fn remove_tree(&self, dir: &str) -> FsResult<()> {
        ignore_missing(std::fs::remove_dir_all(real_path(dir)))
    }

    fn rename(&self, from: &str, to: &str) -> FsResult<()> {
        std::fs::rename(real_path(from), real_path(to)).map_err(|error| classify(&error))
    }

    fn list_files(&self, dir: &str) -> Vec<String> {
        list(dir, |kind| kind.is_file())
    }

    fn list_dirs(&self, dir: &str) -> Vec<String> {
        list(dir, |kind| kind.is_dir())
    }
}

/// Les noms d'un dossier dont la nature convient, triés ; dossier absent : rien.
fn list(dir: &str, wanted: impl Fn(&std::fs::FileType) -> bool) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(real_path(dir)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| wanted(&kind)))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}
