//! Lancer un processus DÉTACHÉ : sa propre session (il survit à celui qui le lance),
//! aucune entrée, sa sortie dans un journal. L'assistant est lancé ainsi par l'app, puis
//! l'app relancée ainsi par l'assistant.

use std::ffi::OsString;
use std::fs::OpenOptions;
use std::path::Path;
use std::process::{Child, Command, Stdio};

/// Lance `exe args…`, détaché, sortie ajoutée à `log`.
pub fn spawn_detached(exe: &Path, args: &[OsString], log: &Path) -> std::io::Result<Child> {
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let out = options.open(log)?;
    let err = out.try_clone()?;
    let mut command = Command::new(exe);
    command.args(args).stdin(Stdio::null()).stdout(out).stderr(err);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY : `setsid` est sûr entre `fork` et `exec` (aucune allocation, aucun verrou).
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command.spawn()
}

/// Le processus `pid` vit-il encore ?
#[cfg(unix)]
pub fn alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    // SAFETY : le signal 0 ne fait que sonder l'existence du processus.
    let sent = unsafe { libc::kill(pid, 0) };
    sent == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Le processus qui nous a lancés (l'app, pour l'assistant) : il change quand elle meurt.
#[cfg(unix)]
pub fn parent() -> u32 {
    // SAFETY : `getppid` ne peut pas échouer.
    u32::try_from(unsafe { libc::getppid() }).unwrap_or(0)
}

#[cfg(not(unix))]
pub fn parent() -> u32 {
    0
}

/// Windows : pas de sonde sans API de plus — l'échange lui-même attend que l'app ait
/// lâché ses fichiers (`swap::rename_retried`).
#[cfg(not(unix))]
pub fn alive(_: u32) -> bool {
    false
}

/// Copie l'assistant hors de ce qu'il va remplacer, exécutable.
pub fn copy_helper(source: &Path, state_dir: &Path) -> std::io::Result<std::path::PathBuf> {
    let target = state_dir.join(crate::layout::HELPER_NAME);
    let _ = std::fs::remove_file(&target);
    std::fs::copy(source, &target)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(target)
}
