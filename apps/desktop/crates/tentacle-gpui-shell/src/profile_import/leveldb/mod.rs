//! Lire une base LEVELDB — le `Local Storage` de Chromium, où Electron gardait tout ce que le web
//! savait (session, réglages de l'appareil). LECTURE SEULE : rien n'est jamais écrit dans le dossier
//! lu (ni verrou, ni journal, ni compactage), il peut donc être celui d'une app encore installée.
//!
//! Les fichiers vivants viennent du MANIFEST désigné par `CURRENT` (tables ajoutées moins tables
//! retirées, journaux à partir de son numéro) ; pour chaque clé, la plus haute séquence l'emporte,
//! un effacement compris. Sans `CURRENT` lisible, tout ce qui est sur le disque est relu (même
//! règle : la plus haute séquence).

pub mod format;
mod snappy;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub mod writer;

use std::collections::BTreeMap;
use std::path::Path;

use format::{Corrupt, Entry, Manifest};

/// Pourquoi une base ne se lit pas (jamais une valeur : seulement la cause).
#[derive(Debug)]
pub enum ReadError {
    Io(std::io::ErrorKind),
    Corrupt(&'static str),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(kind) => write!(f, "lecture du disque : {kind}"),
            Self::Corrupt(cause) => write!(f, "base abîmée : {cause}"),
        }
    }
}

impl From<Corrupt> for ReadError {
    fn from(corrupt: Corrupt) -> Self {
        Self::Corrupt(corrupt.0)
    }
}

impl From<std::io::Error> for ReadError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.kind())
    }
}

/// Le contenu VIVANT de la base : chaque clé et sa dernière valeur.
pub fn read(dir: &Path) -> Result<BTreeMap<Vec<u8>, Vec<u8>>, ReadError> {
    let manifest = live_files(dir);
    let mut latest: BTreeMap<Vec<u8>, (u64, Option<Vec<u8>>)> = BTreeMap::new();
    let mut keep = |entries: Vec<Entry>| {
        for (key, sequence, value) in entries {
            match latest.get(&key) {
                Some((known, _)) if *known >= sequence => {}
                _ => {
                    latest.insert(key, (sequence, value));
                }
            }
        }
    };
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some((number, extension)) = numbered(&name) else {
            continue;
        };
        match extension {
            "ldb" | "sst" if manifest.as_ref().is_none_or(|live| live.tables.contains(&number)) => {
                keep(format::table_entries(&std::fs::read(entry.path())?)?);
            }
            "log" if manifest.as_ref().is_none_or(|live| live_log(live, number)) => {
                for record in format::log_records(&std::fs::read(entry.path())?) {
                    // Un lot abîmé (fin d'écriture coupée) s'ignore, comme LevelDB le fait.
                    if let Ok(entries) = format::batch_entries(&record) {
                        keep(entries);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(latest
        .into_iter()
        .filter_map(|(key, (_, value))| value.map(|value| (key, value)))
        .collect())
}

/// `000123.ldb` → (123, « ldb »).
fn numbered(name: &str) -> Option<(u64, &str)> {
    let (stem, extension) = name.split_once('.')?;
    Some((stem.parse().ok()?, extension))
}

fn live_log(manifest: &Manifest, number: u64) -> bool {
    number >= manifest.log_number || (manifest.prev_log_number != 0 && number == manifest.prev_log_number)
}

/// Le MANIFEST courant ; `None` s'il ne se lit pas (on relit alors tout le dossier).
fn live_files(dir: &Path) -> Option<Manifest> {
    let current = std::fs::read_to_string(dir.join("CURRENT")).ok()?;
    let name = current.trim();
    if name.is_empty() || name.contains(['/', '\\']) {
        return None;
    }
    let records = format::log_records(&std::fs::read(dir.join(name)).ok()?);
    format::manifest(&records).ok()
}
