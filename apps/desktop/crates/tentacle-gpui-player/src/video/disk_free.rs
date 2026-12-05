//! La PLACE LIBRE du disque d'un dossier (octets) — `std` ne la dit pas. Pour la réserve sur disque
//! (`disk_reserve.rs`) : elle ne s'y range que si le disque du cache garde de la place, et cesse
//! d'y écrire s'il se remplit. `None` : dossier introuvable, système sans mesure.

use std::path::Path;

#[cfg(unix)]
pub(crate) fn free_bytes(dir: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c_path = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY : chemin terminé par zéro, structure de sortie à nous.
    let status = unsafe { libc::statvfs(c_path.as_ptr(), stats.as_mut_ptr()) };
    if status != 0 {
        return None;
    }
    // SAFETY : `statvfs` a réussi, la structure est remplie.
    let stats = unsafe { stats.assume_init() };
    // `f_bavail` et `f_frsize` : u32 ou u64 selon le système.
    let available = u128::from(stats.f_bavail) * u128::from(stats.f_frsize);
    u64::try_from(available).ok()
}

#[cfg(windows)]
pub(crate) fn free_bytes(dir: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(dir: *const u16, available: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut available = 0_u64;
    // SAFETY : chemin terminé par zéro ; la sortie est à nous, les deux autres ne sont pas demandées.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &raw mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(available)
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn free_bytes(_dir: &Path) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_free_space_of_a_real_folder_is_measured_and_a_missing_one_is_unknown() {
        let free = free_bytes(&std::env::temp_dir()).expect("le dossier temporaire a un disque");
        assert!(free > 0);
        assert_eq!(free_bytes(Path::new("/dossier/qui/n/existe/pas/tentacle")), None);
    }
}
