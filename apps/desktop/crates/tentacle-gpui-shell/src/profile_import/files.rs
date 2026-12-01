//! Amener des FICHIERS d'un profil d'avant dans celui-ci : déplacer un dossier (même disque :
//! instantané, aucun double), sinon le copier ; ne jamais écraser ce qui est déjà là.

use std::path::Path;

/// Un identifiant qui devient un nom de dossier : lettres, chiffres, `-`, `_` (les `item_id` de
/// Jellyfin, `ext-…` des titres d'extension). Tout autre : refusé (jamais une traversée).
pub fn safe_component(name: &str) -> bool {
    !name.is_empty() && name.len() <= 128 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Amène `source` à `target` : déplacé s'il n'y est pas encore (copié si le déplacement échoue),
/// fusionné entrée par entrée s'il y est (ce qui est déjà là reste). Vrai : `target` a tout.
pub fn move_tree(source: &Path, target: &Path) -> bool {
    let Ok(kind) = std::fs::symlink_metadata(source) else {
        return target.exists();
    };
    if kind.file_type().is_symlink() {
        // Un lien n'a rien à faire dans un dossier de médias : laissé, jamais suivi.
        return false;
    }
    if !target.exists() {
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::rename(source, target).is_ok() {
            return true;
        }
        return copy_tree(source, target);
    }
    if !(kind.is_dir() && target.is_dir()) {
        return true;
    }
    let Ok(entries) = std::fs::read_dir(source) else {
        return false;
    };
    let mut complete = true;
    for entry in entries.flatten() {
        complete &= move_tree(&entry.path(), &target.join(entry.file_name()));
    }
    complete
}

/// Copie récursive (`std::fs::copy` : un clone instantané sur APFS), sans écraser.
fn copy_tree(source: &Path, target: &Path) -> bool {
    let Ok(kind) = std::fs::symlink_metadata(source) else {
        return false;
    };
    if kind.is_file() {
        return target.exists() || std::fs::copy(source, target).is_ok();
    }
    if !kind.is_dir() || std::fs::create_dir_all(target).is_err() {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(source) else {
        return false;
    };
    let mut complete = true;
    for entry in entries.flatten() {
        complete &= copy_tree(&entry.path(), &target.join(entry.file_name()));
    }
    complete
}

/// Copie un fichier s'il manque ici (le profil d'avant le garde).
pub fn copy_if_missing(source: &Path, target: &Path) -> bool {
    if target.exists() || !source.is_file() {
        return false;
    }
    if let Some(parent) = target.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::copy(source, target).is_ok()
}

#[cfg(test)]
mod tests {
    use super::{move_tree, safe_component};

    #[test]
    fn only_plain_names_become_folders() {
        assert!(safe_component("9524cf56933d12fb398cf27057460eae"));
        assert!(safe_component("ext-bab4ec6903acadbf498d5775b7319b57"));
        for bad in ["", "..", "a/b", "a\\b", "é", "a b"] {
            assert!(!safe_component(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_folder_moves_and_what_is_already_there_stays() {
        let root = std::env::temp_dir().join(format!("tentacle-move-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (source, target) = (root.join("avant/media/x"), root.join("ici/media/x"));
        std::fs::create_dir_all(&source).expect("source");
        std::fs::write(source.join("audio.m4a"), "avant").expect("fichier");
        std::fs::write(source.join("cover.jpg"), "avant").expect("fichier");
        assert!(move_tree(&source, &target));
        assert!(!source.exists(), "déplacé, pas doublé");
        assert_eq!(std::fs::read_to_string(target.join("audio.m4a")).unwrap(), "avant");
        // Un second dossier du même titre : seules les entrées manquantes entrent.
        std::fs::create_dir_all(&source).expect("source");
        std::fs::write(source.join("cover.jpg"), "autre").expect("fichier");
        std::fs::write(source.join("sous-titres.srt"), "neuf").expect("fichier");
        assert!(move_tree(&source, &target));
        assert_eq!(std::fs::read_to_string(target.join("cover.jpg")).unwrap(), "avant");
        assert!(target.join("sous-titres.srt").is_file());
        assert!(move_tree(&root.join("absent"), &target), "rien à amener, tout est là");
        assert!(!move_tree(&root.join("absent"), &root.join("absent-aussi")));
        let _ = std::fs::remove_dir_all(&root);
    }
}
