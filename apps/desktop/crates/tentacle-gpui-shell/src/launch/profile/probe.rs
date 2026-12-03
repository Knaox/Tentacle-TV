//! Les FAITS que lit la règle du profil : l'état du dossier de l'app installée, et si elle tourne.
//! Tout ce qui décide est pur (`installed_of`, `chromium_lock_live`) ; le reste ne fait que lire.
//!
//! L'app installée tourne-t-elle ?
//! - macOS : un processus de `/Applications/Tentacle TV.app` (le `pgrep` de `run.sh` du 01/12) ;
//! - Linux : le verrou d'instance de Chromium — l'AppImage d'Electron pose le lien `SingletonLock` →
//!   `<hôte>-<pid>` (`app.requestSingleInstanceLock()`), retiré à la fermeture, dans son dossier
//!   d'ORIGINE `~/.config/Tentacle TV` et non dans son profil (vu sur la vraie AppImage 1.42.0 ;
//!   `dirs.rs` › `chromium_dirs` regarde les deux) ; il n'engage que si ce processus vit encore (un
//!   lien resté d'un arrêt brutal ne bloque pas) ;
//! - Windows : le `lockfile` de Chromium dans ces mêmes dossiers (effacé à la fermeture), ou un
//!   processus `Tentacle.exe` (le bureau du Store ; le binaire de développement s'appelle
//!   `tentacle-gpui.exe`).
//!
//! Le bureau GPUI livré, lui, tient le verrou du profil (`lock.rs`) : c'est lui qui refuse.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::dirs::Dirs;
use super::rule::{Installed, Os};

/// Ce que le bureau GPUI écrit en premier dans un dossier qu'il reprend.
const STORE_FILE: &str = "tentacle-store.json";

/// L'état du dossier de l'app installée. PUR, testé.
pub fn installed_of(exists: bool, taken_over: bool, merged_exists: bool) -> Installed {
    match (exists, merged_exists, taken_over) {
        (false, ..) => Installed::Absent,
        (true, true, _) => Installed::Split,
        (true, false, true) => Installed::TakenOver,
        (true, false, false) => Installed::Present,
    }
}

pub fn installed_state(dirs: &Dirs) -> Installed {
    installed_of(
        dirs.installed.is_dir(),
        dirs.installed.join(STORE_FILE).is_file(),
        dirs.merged_with.as_deref().is_some_and(Path::is_dir),
    )
}

/// `<hôte>-<pid>`, la cible du lien `SingletonLock` (l'hôte peut porter des tirets). PUR, testé.
pub fn chromium_lock_owner(target: &str) -> Option<(&str, u32)> {
    let (host, pid) = target.rsplit_once('-')?;
    Some((host, pid.parse().ok()?)).filter(|(host, _)| !host.is_empty())
}

/// Le verrou de Chromium engage-t-il encore ? Une cible illisible ou d'une AUTRE machine : oui (on
/// ne devine pas — Chromium lui-même refuse ce profil) ; la même machine : si le processus vit.
pub fn chromium_lock_live(target: &str, hostname: &str, alive: &dyn Fn(u32) -> bool) -> bool {
    match chromium_lock_owner(target) {
        Some((host, pid)) if host == hostname => alive(pid),
        _ => true,
    }
}

fn linux_installed_open(chromium_dirs: &[PathBuf]) -> bool {
    let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
    chromium_dirs.iter().any(|dir| {
        std::fs::read_link(dir.join("SingletonLock")).is_ok_and(|target| {
            chromium_lock_live(&target.to_string_lossy(), hostname.trim(), &|pid| {
                Path::new("/proc").join(pid.to_string()).exists()
            })
        })
    })
}

fn quiet(program: &str, args: &[&str]) -> Option<std::process::Output> {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
}

fn windows_installed_open(chromium_dirs: &[PathBuf]) -> bool {
    if chromium_dirs.iter().any(|dir| dir.join("lockfile").exists()) {
        return true;
    }
    ["Tentacle.exe", "Tentacle TV.exe"].iter().any(|image| {
        let filter = format!("IMAGENAME eq {image}");
        quiet("tasklist", &["/FI", &filter, "/NH", "/FO", "CSV"])
            .is_some_and(|out| String::from_utf8_lossy(&out.stdout).contains(&format!("\"{image}\"")))
    })
}

/// L'app installée tourne-t-elle sur ce profil ? (Lu seulement quand la règle peut s'en servir.)
pub fn installed_open(os: Os, dirs: &Dirs) -> bool {
    match os {
        Os::Mac => quiet("pgrep", &["-f", "/Applications/Tentacle TV.app/Contents/MacOS/"])
            .is_some_and(|out| out.status.success()),
        Os::Linux => linux_installed_open(&dirs.chromium_dirs),
        Os::Windows => windows_installed_open(&dirs.chromium_dirs),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_state_reads_three_facts() {
        assert_eq!(installed_of(false, false, false), Installed::Absent);
        // Un `%APPDATA%\com.tentacle.media` sans paquet installé : pas d'app installée.
        assert_eq!(installed_of(false, false, true), Installed::Absent);
        assert_eq!(installed_of(true, false, false), Installed::Present);
        assert_eq!(installed_of(true, true, false), Installed::TakenOver);
        assert_eq!(installed_of(true, true, true), Installed::Split);
        assert_eq!(installed_of(true, false, true), Installed::Split);
    }

    #[test]
    fn the_chromium_lock_names_a_host_and_a_process() {
        assert_eq!(chromium_lock_owner("bazzite-4242"), Some(("bazzite", 4242)));
        assert_eq!(chromium_lock_owner("mon-poste-fixe-17"), Some(("mon-poste-fixe", 17)));
        for bad in ["", "bazzite", "bazzite-", "-12", "bazzite-douze"] {
            assert_eq!(chromium_lock_owner(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_lock_left_by_a_dead_process_does_not_hold() {
        let alive = |pid: u32| pid == 4242;
        assert!(chromium_lock_live("bazzite-4242", "bazzite", &alive));
        assert!(
            !chromium_lock_live("bazzite-999", "bazzite", &alive),
            "arrêt brutal : le lien reste, plus personne"
        );
        // Une autre machine, une cible illisible : on ne devine pas.
        assert!(chromium_lock_live("autre-999", "bazzite", &alive));
        assert!(chromium_lock_live("n'importe quoi", "bazzite", &alive));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_linux_probe_follows_the_singleton_link_wherever_chromium_put_it() {
        let root = std::env::temp_dir().join(format!("tentacle-probe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // Le dossier d'origine d'Electron (`~/.config/Tentacle TV`) et son profil.
        let dirs = [root.join("config"), root.join("profil")];
        for dir in &dirs {
            std::fs::create_dir_all(dir).expect("dossier");
        }
        assert!(!linux_installed_open(&dirs), "pas de lien : l'app est fermée");
        let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname").expect("hôte");
        let link = |dir: &Path, pid: u32| {
            let _ = std::fs::remove_file(dir.join("SingletonLock"));
            std::os::unix::fs::symlink(format!("{}-{pid}", hostname.trim()), dir.join("SingletonLock")).expect("lien");
        };
        // Un pid au-delà de `pid_max` (4 194 304 au plus) : personne.
        link(&dirs[1], u32::MAX - 1);
        assert!(
            !linux_installed_open(&dirs),
            "arrêt brutal : le lien reste, plus personne"
        );
        link(&dirs[0], std::process::id());
        assert!(
            linux_installed_open(&dirs),
            "le processus du lien vit (dossier d'origine)"
        );
        link(&dirs[0], u32::MAX - 1);
        link(&dirs[1], std::process::id());
        assert!(linux_installed_open(&dirs), "le processus du lien vit (profil)");
        let _ = std::fs::remove_dir_all(&root);
    }
}
