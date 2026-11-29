//! L'ÉCHANGE des deux copies, app fermée : atomique quand le système de fichiers le
//! permet (`renamex_np(RENAME_SWAP)` sur APFS, `renameat2(RENAME_EXCHANGE)` sous Linux),
//! sinon deux `rename` avec remise en place si le second échoue. Vaut pour un dossier
//! (paquet `.app`, installation Windows) comme pour un fichier (AppImage).

use std::path::Path;
use std::time::{Duration, Instant};

/// Efface un fichier ou un dossier entier ; un chemin vide ou racine n'est jamais touché.
pub fn remove_tree(path: &Path) {
    if path.as_os_str().is_empty() || path.parent().is_none() {
        return;
    }
    let _ = match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(_) => Ok(()),
    };
}

#[cfg(unix)]
fn c_path(path: &Path) -> Option<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(path.as_os_str().as_bytes()).ok()
}

/// Échange atomique de deux chemins du même volume ; faux : pas possible ici.
#[cfg(target_os = "macos")]
fn exchange(a: &Path, b: &Path) -> bool {
    let (Some(a), Some(b)) = (c_path(a), c_path(b)) else {
        return false;
    };
    // SAFETY : deux chaînes C valides, vivantes pendant l'appel.
    unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) == 0 }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn exchange(a: &Path, b: &Path) -> bool {
    let (Some(a), Some(b)) = (c_path(a), c_path(b)) else {
        return false;
    };
    // L'appel système direct : `renameat2` manque à certaines bibliothèques C (musl ancien).
    // SAFETY : deux chaînes C valides, vivantes pendant l'appel.
    let done = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            libc::RENAME_EXCHANGE,
        )
    };
    done == 0
}

#[cfg(not(unix))]
fn exchange(_: &Path, _: &Path) -> bool {
    false // Windows n'échange pas deux dossiers d'un geste.
}

/// `rename`, réessayé : sous Windows, l'app qui vient de se fermer (ou un antivirus)
/// retient ses fichiers quelques secondes.
fn rename_retried(from: &Path, to: &Path) -> std::io::Result<()> {
    let patience = if cfg!(windows) {
        Duration::from_secs(30)
    } else {
        Duration::ZERO
    };
    let started = Instant::now();
    loop {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(error) if started.elapsed() >= patience => return Err(error),
            Err(_) => std::thread::sleep(Duration::from_millis(250)),
        }
    }
}

/// Met `staged` à la place de `app` et garde l'ancienne copie en `previous`.
/// Rend « atomique ? » ; en cas d'échec, `app` est resté (ou remis) en place.
pub fn swap_in(app: &Path, staged: &Path, previous: &Path) -> Result<bool, String> {
    remove_tree(previous);
    if exchange(staged, app) {
        // `staged` porte maintenant l'ancienne copie.
        std::fs::rename(staged, previous).map_err(|error| format!("keep-previous:{}", error.kind()))?;
        return Ok(true);
    }
    rename_retried(app, previous).map_err(|error| format!("move-old:{}", error.kind()))?;
    if let Err(error) = rename_retried(staged, app) {
        let _ = std::fs::rename(previous, app);
        return Err(format!("move-new:{}", error.kind()));
    }
    Ok(false)
}

/// Remet l'ancienne copie à la place de la nouvelle, qui est effacée.
pub fn swap_back(app: &Path, previous: &Path) -> Result<(), String> {
    if exchange(previous, app) {
        remove_tree(previous); // porte maintenant la copie fautive
        return Ok(());
    }
    let mut failed = previous.as_os_str().to_owned();
    failed.push(".failed");
    let failed = std::path::PathBuf::from(failed);
    remove_tree(&failed);
    rename_retried(app, &failed).map_err(|error| format!("move-failed:{}", error.kind()))?;
    if let Err(error) = rename_retried(previous, app) {
        let _ = std::fs::rename(&failed, app);
        return Err(format!("restore:{}", error.kind()));
    }
    remove_tree(&failed);
    Ok(())
}
