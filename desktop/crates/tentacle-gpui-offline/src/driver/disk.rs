//! L'ESPACE LIBRE du disque des médias gardés — ce que le moteur demande pour accepter un lot
//! (« refusé en bloc faute de place ») et que lui-même ne sait pas mesurer (`std` ne le dit
//! pas). Le dossier est posé par le pilote à son ouverture (`drive`).

use std::path::PathBuf;
use std::sync::OnceLock;

static MEDIA_ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Le dossier des médias gardés (une fois, au démarrage du pilote).
pub fn set_media_root(root: PathBuf) {
    let _ = MEDIA_ROOT.set(root);
}

/// Le dossier des médias gardés (`<données>/downloads`), une fois le pilote lancé.
pub fn media_root() -> Option<PathBuf> {
    MEDIA_ROOT.get().cloned()
}

/// Les octets libres sous le dossier des médias (son parent s'il n'existe pas encore) ;
/// `None` : inconnu (dossier introuvable, système sans mesure).
pub fn free_bytes() -> Option<i64> {
    let root = MEDIA_ROOT.get()?;
    let probe = if root.exists() { root.as_path() } else { root.parent()? };
    free_bytes_at(probe)
}

#[cfg(unix)]
fn free_bytes_at(path: &std::path::Path) -> Option<i64> {
    use std::os::unix::ffi::OsStrExt;
    let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY : chemin terminé par zéro, structure de sortie à nous.
    let status = unsafe { libc::statvfs(c_path.as_ptr(), stats.as_mut_ptr()) };
    if status != 0 {
        return None;
    }
    // SAFETY : `statvfs` a réussi, la structure est remplie.
    let stats = unsafe { stats.assume_init() };
    let available = u128::from(stats.f_bavail) * u128::from(stats.f_frsize);
    i64::try_from(available).ok()
}

#[cfg(windows)]
fn free_bytes_at(path: &std::path::Path) -> Option<i64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::PCWSTR;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut available = 0_u64;
    // SAFETY : chemin terminé par zéro ; la sortie est à nous, les deux autres ne sont pas demandées.
    unsafe { GetDiskFreeSpaceExW(PCWSTR(wide.as_ptr()), Some(&raw mut available), None, None) }.ok()?;
    i64::try_from(available).ok()
}

#[cfg(not(any(unix, windows)))]
fn free_bytes_at(_path: &std::path::Path) -> Option<i64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(unix, windows))]
    #[test]
    fn the_free_space_of_a_real_folder_is_measured() {
        let free = free_bytes_at(&std::env::temp_dir()).expect("le dossier temporaire existe");
        assert!(free > 0);
        assert_eq!(free_bytes_at(std::path::Path::new("/nulle/part/ici")), None);
    }
}
