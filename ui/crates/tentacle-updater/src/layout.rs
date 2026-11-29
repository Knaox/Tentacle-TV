//! OÙ vit l'installation, et où se préparent ses copies — une seule forme pour les trois
//! systèmes : `app` est CE QUI SE REMPLACE (le paquet `.app` de macOS, le fichier AppImage
//! de Linux, le dossier par utilisateur de Windows), `exec` ce qui se LANCE dedans.
//!
//!   /Applications/Tentacle.app            ← app
//!   /Applications/.Tentacle.app.update/   ← la nouvelle copie, préparée À CÔTÉ (même volume)
//!   /Applications/.Tentacle.app.previous  ← l'ancienne, gardée le temps de l'essai

use std::path::{Path, PathBuf};

/// Le nom de l'assistant de remplacement, à côté de l'exécutable de l'app.
pub const HELPER_NAME: &str = if cfg!(windows) {
    "tentacle-update.exe"
} else {
    "tentacle-update"
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    /// Ce qui se remplace d'un bloc.
    pub app: PathBuf,
    /// L'exécutable à lancer, RELATIF à `app` ; vide : `app` lui-même (AppImage).
    pub exec: PathBuf,
}

/// Pourquoi l'app ne peut pas se remplacer ici (codes dits à l'écran par le moteur).
pub type Why = &'static str;

impl Install {
    /// L'installation d'après l'exécutable en cours (et `$APPIMAGE` sous Linux).
    pub fn detect(current_exe: &Path, appimage: Option<&Path>) -> Result<Self, Why> {
        if cfg!(target_os = "macos") {
            // …/Tentacle.app/Contents/MacOS/Tentacle
            let macos = current_exe.parent().ok_or("not-a-bundle")?;
            let app = macos.parent().and_then(Path::parent).ok_or("not-a-bundle")?;
            let bundled = app.extension().is_some_and(|e| e == "app") && macos.ends_with("Contents/MacOS");
            let exec = current_exe.strip_prefix(app).map_err(|_| "not-a-bundle")?;
            return if bundled {
                Ok(Self::new(app, exec))
            } else {
                Err("not-a-bundle")
            };
        }
        if cfg!(target_os = "windows") {
            let dir = current_exe.parent().ok_or("not-installed")?;
            let exec = current_exe.file_name().ok_or("not-installed")?;
            return Ok(Self::new(dir, Path::new(exec)));
        }
        match appimage.filter(|path| path.is_absolute() && path.is_file()) {
            Some(file) => Ok(Self::new(file, Path::new(""))),
            None => Err("not-appimage"),
        }
    }

    pub fn new(app: &Path, exec: &Path) -> Self {
        Self {
            app: app.to_owned(),
            exec: exec.to_owned(),
        }
    }

    fn sibling(&self, suffix: &str) -> PathBuf {
        let name = self.app.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
        self.app.with_file_name(format!(".{name}.{suffix}"))
    }

    /// Où la nouvelle copie se prépare : à côté de l'app, sur le même volume.
    pub fn staging_root(&self) -> PathBuf {
        self.sibling("update")
    }

    /// L'ancienne copie, gardée pour revenir en arrière.
    pub fn previous(&self) -> PathBuf {
        self.sibling("previous")
    }

    /// L'exécutable à lancer dans une copie donnée (`app`, ou l'ancienne).
    pub fn executable_in(&self, copy: &Path) -> PathBuf {
        if self.exec.as_os_str().is_empty() {
            copy.to_owned()
        } else {
            copy.join(&self.exec)
        }
    }

    /// L'app peut-elle se remplacer elle-même ici ? `helper` : l'assistant livré avec elle.
    pub fn can_self_replace(&self, helper: &Path) -> Result<(), Why> {
        let text = self.app.to_string_lossy();
        // Gatekeeper a « transloqué » l'app (lancée depuis Téléchargements sans être déplacée).
        if text.contains("/AppTranslocation/") {
            return Err("translocated");
        }
        let parent = self.app.parent().ok_or("not-writable")?;
        if !writable(parent) || !writable(&self.app) {
            // Lancée depuis l'image disque : le volume est en lecture seule.
            return Err(if text.starts_with("/Volumes/") {
                "read-only-volume"
            } else {
                "not-writable"
            });
        }
        if !helper.is_file() {
            return Err("no-helper");
        }
        Ok(())
    }
}

#[cfg(unix)]
fn writable(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY : `path` est une chaîne C valide, vivante pendant l'appel.
    unsafe { libc::access(path.as_ptr(), libc::W_OK) == 0 }
}

#[cfg(not(unix))]
fn writable(path: &Path) -> bool {
    // Windows : pas de bit fiable — on essaie (un dossier : y créer un fichier ; un fichier : l'ouvrir).
    if path.is_dir() {
        let probe = path.join(".tentacle-write-probe");
        let created = std::fs::File::create(&probe).is_ok();
        let _ = std::fs::remove_file(&probe);
        return created;
    }
    std::fs::OpenOptions::new().append(true).open(path).is_ok()
}

/// La clé de l'archive de CET appareil dans le manifeste, pour une app qui se remplace
/// elle-même (`package` vide) ou qu'un gestionnaire de paquets installe (« deb », « rpm »…).
pub fn platform_key(os: &str, arch: &str, package: &str) -> String {
    let arch = match arch {
        "aarch64" => "arm64",
        other => other,
    };
    match (os, package) {
        ("macos", _) => format!("macos-{arch}"),
        ("windows", _) => format!("windows-{arch}-zip"),
        (_, "") => format!("linux-{arch}-appimage"),
        (_, package) => format!("linux-{arch}-{package}"),
    }
}

/// L'architecture de la MACHINE (au sens de `std::env::consts::ARCH`). Sur macOS, un paquet Intel
/// ouvert par Rosetta sur un Mac Apple Silicon se sait traduit (`sysctl.proc_translated`) : il
/// demande l'archive `macos-arm64` et accepte une copie arm64, et la mise à jour suivante le rend
/// natif. Partout ailleurs : l'architecture compilée.
pub fn machine_arch() -> &'static str {
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        let mut translated: libc::c_int = 0;
        let mut size = std::mem::size_of::<libc::c_int>();
        // SAFETY : un entier, sa taille ; le nom est une chaîne C statique.
        let read = unsafe {
            libc::sysctlbyname(
                c"sysctl.proc_translated".as_ptr(),
                (&mut translated as *mut libc::c_int).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if read == 0 && translated == 1 {
            return "aarch64";
        }
    }
    std::env::consts::ARCH
}
