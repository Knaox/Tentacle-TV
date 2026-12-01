//! La REPRISE DU PROFIL, une fois par dossier de données, au démarrage, AVANT le moteur (J-1, J-2) :
//! ce que savait l'app d'avant — Electron (son `localStorage`), puis la 1.50 TestFlight qui rangeait
//! ses données dans le dossier d'essai — entre dans le stockage de CE bureau, sous les MÊMES clés
//! (`store.rs` : mêmes noms, mêmes formats que le web). Session, identité de l'appareil, profil de la
//! Famille retenu, réglages, nouveautés vues ; les titres gardés de la 1.50 d'avant. Rien n'est
//! écrit ni effacé dans le dossier d'Electron (lu seulement).
//!
//! Les règles (ce qui ne s'écrase jamais, la session en bloc) : `plan.rs`. Le marqueur
//! (`tentacle_profile_import`) dit ce qui s'est passé, sans un secret ; présent, plus rien.
//!
//! ⚠️ Les valeurs portent des jetons : le journal ne dit que des NOMBRES et des origines.

mod files;
pub mod leveldb;
pub mod local_storage;
mod offline;
pub mod plan;
mod previous;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::json;
use tentacle_client::bridge::KeyValue;

use plan::{MARKER_KEY, Origin, Source, Step};

/// Ce que la reprise a trouvé côté Electron.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ElectronState {
    Absent,
    Read,
    Unreadable,
}

/// Reprend le profil d'avant dans `data_dir`, une seule fois. `fresh` (`--fresh`) : le profil
/// repart de zéro, la reprise est marquée faite sans rien reprendre.
pub fn run(data_dir: &Path, storage: &dyn KeyValue, fresh: bool) {
    if storage.get(MARKER_KEY).ok().flatten().is_some() {
        return;
    }
    if fresh {
        let marker = json!({ "v": 1, "at": now_ms(), "skipped": "fresh" });
        let _ = storage.set(MARKER_KEY, &marker.to_string());
        return;
    }
    let mut sources = Vec::new();
    let previous_dir = previous::profile_dir(data_dir);
    if let Some(dir) = &previous_dir {
        sources.push(Source {
            origin: Origin::Previous,
            pairs: previous::pairs(dir, storage),
        });
    }
    let (electron, pairs) = electron_pairs(data_dir);
    if let Some(pairs) = pairs {
        sources.push(Source {
            origin: Origin::Electron,
            pairs,
        });
    }
    let current = |key: &str| storage.get(key).ok().flatten();
    let plan = plan::plan(&current, &sources, electron != ElectronState::Absent);
    let mut failed = 0;
    for step in &plan.steps {
        let done = match step {
            Step::Set(key, value) => storage.set(key, value),
            Step::Remove(key) => storage.remove(key),
        };
        failed += usize::from(done.is_err());
    }
    let titles = offline::run(data_dir, previous_dir.as_deref(), storage);
    if let Some(dir) = &previous_dir {
        previous::bring_files(dir, data_dir);
    }
    let from: Vec<&str> = sources.iter().map(|source| source.origin.name()).collect();
    let marker = json!({
        "v": 1,
        "at": now_ms(),
        "from": from,
        "electron": match electron {
            ElectronState::Absent => "absent",
            ElectronState::Read => "read",
            ElectronState::Unreadable => "unreadable",
        },
        "session": plan.session.name(),
        "keys": plan.filled,
        "failed": failed,
        "titles": titles,
    });
    log::info!("[reprise] profil repris : {marker}");
    let _ = storage.set(MARKER_KEY, &marker.to_string());
}

/// Les paires du `localStorage` d'Electron rangé dans ce dossier, s'il y en a un.
fn electron_pairs(data_dir: &Path) -> (ElectronState, Option<BTreeMap<String, String>>) {
    if !local_storage::database_dir(data_dir).is_dir() {
        return (ElectronState::Absent, None);
    }
    match local_storage::read_origin(data_dir, local_storage::ELECTRON_ORIGIN) {
        Ok(pairs) => (ElectronState::Read, Some(pairs)),
        Err(error) => {
            // La cause seulement (jamais une valeur) ; l'app s'ouvre sur la connexion.
            log::warn!("[reprise] le localStorage d'Electron ne se lit pas ({error})");
            (ElectronState::Unreadable, None)
        }
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
}
