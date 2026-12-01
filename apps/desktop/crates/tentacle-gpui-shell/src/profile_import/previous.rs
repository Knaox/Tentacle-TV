//! Le profil de la 1.50 D'AVANT : la 1.50 TestFlight (build 1533332) rangeait ses données dans le
//! dossier d'ESSAI (`com.tentacle.media.gpui-essai`), voisin du dossier de l'app livrée. Il est déjà
//! au format de CE bureau : son stockage, son coffre, sa base du moteur, ses photos hors ligne.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use tentacle_client::bridge::KeyValue;

use super::files::copy_if_missing;
use crate::launch::{PRODUCTION_FOLDER, TRIAL_FOLDER};
use crate::secure::SECRET_KEYS;

/// Le profil d'essai voisin, quand ce dossier est celui de l'app livrée. Jamais ailleurs : le
/// développement vit DANS le dossier d'essai et n'a rien à reprendre.
pub fn profile_dir(data_dir: &Path) -> Option<PathBuf> {
    if data_dir.file_name()? != PRODUCTION_FOLDER {
        return None;
    }
    Some(data_dir.parent()?.join(TRIAL_FOLDER)).filter(|dir| dir.is_dir())
}

/// Un fichier de paires (`tentacle-store.json`, `tentacle-vault.json`) ; illisible : vide.
pub fn read_pairs(path: &Path) -> BTreeMap<String, String> {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Ce que la 1.50 d'avant savait : son stockage, et ses secrets — son coffre en fichier (Windows,
/// Linux), ou le Trousseau, PARTAGÉ avec ce lancement (même service : la valeur est déjà là, elle
/// est dite telle quelle pour que le bloc de session reste entier).
pub fn pairs(dir: &Path, storage: &dyn KeyValue) -> BTreeMap<String, String> {
    let mut pairs = read_pairs(&dir.join("tentacle-store.json"));
    let vault = dir.join("tentacle-vault.json");
    if vault.is_file() {
        pairs.extend(read_pairs(&vault));
    } else {
        for key in SECRET_KEYS {
            if let Some(value) = storage.get(key).ok().flatten().filter(|value| !value.is_empty()) {
                pairs.insert(key.to_owned(), value);
            }
        }
    }
    pairs
}

/// La base du moteur (ajouts déjà vus, mémoire de l'aléatoire d'Octave) si ce lancement n'en a pas
/// encore, et les photos hors ligne des comptes. Rien n'est retiré du profil d'avant.
pub fn bring_files(previous: &Path, data_dir: &Path) {
    let core = data_dir.join("tentacle-core.db");
    if !core.exists() && copy_if_missing(&previous.join("tentacle-core.db"), &core) {
        copy_if_missing(
            &previous.join("tentacle-core.db-wal"),
            &data_dir.join("tentacle-core.db-wal"),
        );
    }
    let Ok(avatars) = std::fs::read_dir(previous.join("avatars")) else {
        return;
    };
    for entry in avatars.flatten() {
        copy_if_missing(&entry.path(), &data_dir.join("avatars").join(entry.file_name()));
    }
}
