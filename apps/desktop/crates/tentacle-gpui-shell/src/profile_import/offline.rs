//! Les TITRES GARDÉS dans la reprise du profil.
//!
//! - Ceux d'Electron sont déjà là : l'app livrée vit dans SON dossier (`tentacle-local.db`,
//!   `downloads/`, même schéma que le moteur). Seul un dossier des médias réglé ailleurs dans
//!   Electron (`settings.storage_root` de sa base) se reporte dans la clé que lit ce bureau.
//! - Ceux de la 1.50 d'avant : leurs fichiers sont DÉPLACÉS dans le dossier des médias d'ici
//!   (même disque : instantané), puis leurs lignes FUSIONNÉES dans la base d'ici
//!   (`tentacle_core::offline::engine::profile_merge`) — seulement les titres dont les fichiers
//!   sont arrivés. Un dossier des médias choisi ailleurs par la 1.50 : non repris (dit au journal).
//!
//! La base de la 1.50 d'avant n'est jamais ouverte en place : une COPIE est lue, puis effacée.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use tentacle_client::bridge::KeyValue;
use tentacle_core::offline::engine::profile_merge;

use super::files::{move_tree, safe_component};
use super::previous::read_pairs;

/// La clé du dossier des médias choisi (`tentacle-gpui-offline` › `settings::ROOT_KEY`).
const ROOT_KEY: &str = "tentacle_downloads_root";
const LOCAL_DB: &str = "tentacle-local.db";
/// La copie de lecture de la base d'avant, effacée après la fusion.
const SCRATCH_DB: &str = "tentacle-import-previous.db";

/// Reporte le dossier des médias d'Electron, puis fusionne les titres de la 1.50 d'avant. Rend le
/// nombre de titres repris de la 1.50.
pub fn run(data_dir: &Path, previous: Option<&Path>, storage: &dyn KeyValue) -> usize {
    let target = data_dir.join(LOCAL_DB);
    let chosen = storage.get(ROOT_KEY).ok().flatten().filter(|root| !root.is_empty());
    if chosen.is_none()
        && target.is_file()
        && let Some(root) = profile_merge::storage_root(&target)
    {
        let _ = storage.set(ROOT_KEY, &root);
    }
    let Some(previous) = previous.filter(|dir| dir.join(LOCAL_DB).is_file()) else {
        return 0;
    };
    if read_pairs(&previous.join("tentacle-store.json")).contains_key(ROOT_KEY) {
        log::warn!("[reprise] les titres gardés de la 1.50 d'avant sont dans un dossier choisi : non repris");
        return 0;
    }
    let root = storage
        .get(ROOT_KEY)
        .ok()
        .flatten()
        .filter(|root| !root.is_empty())
        .map_or_else(|| data_dir.join("downloads"), PathBuf::from);
    let scratch = data_dir.join(SCRATCH_DB);
    let titles = merge_previous(&target, previous, &scratch, &previous.join("downloads"), &root);
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", scratch.display()));
    }
    titles
}

fn merge_previous(target: &Path, previous: &Path, scratch: &Path, from_root: &Path, to_root: &Path) -> usize {
    for suffix in ["", "-wal"] {
        let source = PathBuf::from(format!("{}{suffix}", previous.join(LOCAL_DB).display()));
        let copy = PathBuf::from(format!("{}{suffix}", scratch.display()));
        let _ = std::fs::remove_file(&copy);
        if source.is_file() && std::fs::copy(&source, &copy).is_err() {
            return 0;
        }
    }
    let candidates = match profile_merge::candidate_items(target, scratch) {
        Ok(candidates) => candidates,
        Err(error) => {
            log::warn!("[reprise] la base de la 1.50 d'avant ne se lit pas : {error}");
            return 0;
        }
    };
    let mut brought = BTreeSet::new();
    for item in candidates.into_iter().filter(|item| safe_component(item)) {
        if move_tree(&from_root.join("media").join(&item), &to_root.join("media").join(&item)) {
            move_tree(&from_root.join("meta").join(&item), &to_root.join("meta").join(&item));
            brought.insert(item);
        }
    }
    move_tree(
        &from_root.join("meta").join("people"),
        &to_root.join("meta").join("people"),
    );
    match profile_merge::merge(target, scratch, &brought) {
        Ok(outcome) => {
            log::info!(
                "[reprise] 1.50 d'avant : {} titres, {} musiques, {} listes, {} rapports en attente",
                outcome.titles,
                outcome.music,
                outcome.collections,
                outcome.reports
            );
            outcome.titles
        }
        Err(error) => {
            log::warn!("[reprise] fusion des titres de la 1.50 d'avant refusée : {error}");
            0
        }
    }
}
