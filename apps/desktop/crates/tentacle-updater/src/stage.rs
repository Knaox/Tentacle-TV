//! PRÉPARER la nouvelle copie à côté de l'app, depuis l'archive déjà vérifiée (taille et
//! SHA-256 signés) : rien ne remplace encore rien.
//!
//! - macOS : `tar` (xz, gzip ou zip ; liens symboliques des frameworks gardés, « .. »
//!   refusé par bsdtar), un seul `.app` attendu ;
//! - Linux : l'archive EST l'AppImage — copiée à côté, rendue exécutable ;
//! - Windows : `tar.exe` (zip), un seul dossier attendu.

use std::path::{Path, PathBuf};

use crate::layout::Install;
use crate::swap::remove_tree;
use crate::verify::{Expected, verify_staged};

/// Abandonne une copie préparée (version retirée du flux, ou remplacée par une plus récente).
pub fn discard(install: &Install) {
    remove_tree(&install.staging_root());
}

/// Extrait `archive` à côté de l'app et la contrôle ; rend la copie prête à échanger.
pub fn stage(install: &Install, archive: &Path, expected: &Expected) -> Result<PathBuf, String> {
    let root = install.staging_root();
    remove_tree(&root);
    let staged = extract(archive, &root).inspect_err(|_| remove_tree(&root))?;
    verify_staged(install, &staged, expected).inspect_err(|_| remove_tree(&root))?;
    Ok(staged)
}

/// L'unique entrée d'un dossier ; `None` s'il y en a zéro ou plusieurs.
#[cfg(any(target_os = "macos", windows))]
fn only_entry(root: &Path) -> Option<PathBuf> {
    let mut entries = std::fs::read_dir(root).ok()?.filter_map(Result::ok);
    let (first, second) = (entries.next()?, entries.next());
    second.is_none().then(|| first.path())
}

#[cfg(any(target_os = "macos", windows))]
fn untar(tar: &str, archive: &Path, root: &Path) -> Result<(), String> {
    std::fs::create_dir(root).map_err(|error| format!("mkdir:{}", error.kind()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700));
    }
    let status = std::process::Command::new(tar)
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(root)
        .status();
    match status {
        Ok(status) if status.success() => Ok(()),
        _ => Err("extract".to_owned()),
    }
}

#[cfg(target_os = "macos")]
fn extract(archive: &Path, root: &Path) -> Result<PathBuf, String> {
    untar("/usr/bin/tar", archive, root)?;
    only_entry(root)
        .filter(|entry| entry.extension().is_some_and(|e| e == "app"))
        .ok_or_else(|| "layout".to_owned())
}

#[cfg(windows)]
fn extract(archive: &Path, root: &Path) -> Result<PathBuf, String> {
    untar("tar.exe", archive, root)?;
    only_entry(root)
        .filter(|entry| entry.is_dir())
        .ok_or_else(|| "layout".to_owned())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn extract(archive: &Path, root: &Path) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    // Une copie (l'archive vit dans le dossier d'état, peut-être sur un autre volume).
    std::fs::copy(archive, root).map_err(|error| format!("copy:{}", error.kind()))?;
    std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o755))
        .map_err(|error| format!("chmod:{}", error.kind()))?;
    Ok(root.to_owned())
}
