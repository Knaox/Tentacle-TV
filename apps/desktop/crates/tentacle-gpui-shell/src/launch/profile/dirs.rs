//! OÙ vivent les profils, par système (PUR, testé) : le dossier de l'app livrée tel qu'ELLE le
//! nomme, le profil d'essai, et le dossier de l'app INSTALLÉE tel qu'un binaire de développement
//! le voit du dehors (le conteneur du Mac App Store, le dossier privé du paquet MSIX).

use std::path::{Path, PathBuf};

use super::rule::Os;

/// Le dossier du profil d'ESSAI du bureau GPUI : à part de celui de l'app livrée.
pub const TRIAL_FOLDER: &str = "com.tentacle.media.gpui-essai";
/// Le dossier de l'app LIVRÉE : celui d'Electron, et de Tauri avant lui (`dataPaths.ts` :
/// « sinon tentacle-local.db est recréée vide … à la mise à jour »). Le hors ligne (base, médias)
/// y est repris tel quel ; le reste de ce qu'Electron savait, par `profile_import` (J-1). La 1.50
/// TestFlight vivait encore dans le dossier d'essai : elle se reprend aussi (J-2).
pub const PRODUCTION_FOLDER: &str = "com.tentacle.media";
/// Le conteneur de l'app du Mac App Store (l'identifiant de la fiche partagée avec iOS et tvOS).
const MAC_CONTAINER: &str = "com.tentacle.mobile";
/// La famille du paquet MSIX (`packaging/windows/AppxManifest.xml.in` : identité réservée par le
/// Partner Center, jamais modifiée).
const WINDOWS_PACKAGE_FAMILY: &str = "DamienROUGE.Tentacle_nc896ct3kqbem";
/// Le nom de l'app d'Electron : son dossier de données D'ORIGINE (`<config>/Tentacle TV`), que
/// Chromium garde pour son verrou d'instance alors même que l'app range tout dans
/// `com.tentacle.media` — vu sur la vraie AppImage 1.42.0 le 03/12 (`SingletonLock` y est).
const ELECTRON_APP_NAME: &str = "Tentacle TV";

/// Les racines de l'environnement, déjà filtrées (absolues).
#[derive(Clone, Copy, Debug, Default)]
pub struct Roots<'a> {
    pub home: Option<&'a Path>,
    pub xdg_data: Option<&'a Path>,
    pub xdg_config: Option<&'a Path>,
    pub appdata: Option<&'a Path>,
    pub local_appdata: Option<&'a Path>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dirs {
    /// Ce que l'app livrée ouvre (son propre regard : dans son conteneur, `HOME` est le conteneur).
    pub production: PathBuf,
    pub trial: PathBuf,
    /// Le dossier de l'app installée, vu d'un binaire de développement.
    pub installed: PathBuf,
    /// Windows : le vrai `%APPDATA%\com.tentacle.media`, que la virtualisation MSIX FUSIONNE avec
    /// le dossier privé du paquet pour l'app installée. S'il existe aussi, le profil est réparti.
    pub merged_with: Option<PathBuf>,
    /// Où le Chromium de l'ancien bureau (Electron) pose son verrou d'instance, tant qu'il tourne
    /// (`SingletonLock` sous Linux, `lockfile` sous Windows). macOS : aucun (un `pgrep` suffit).
    pub chromium_dirs: Vec<PathBuf>,
}

pub fn dirs(os: Os, roots: Roots<'_>) -> Option<Dirs> {
    match os {
        Os::Mac => {
            let home = roots.home?;
            let support = Path::new("Library").join("Application Support");
            Some(Dirs {
                production: home.join(&support).join(PRODUCTION_FOLDER),
                trial: home.join(&support).join(TRIAL_FOLDER),
                installed: home
                    .join("Library")
                    .join("Containers")
                    .join(MAC_CONTAINER)
                    .join("Data")
                    .join(&support)
                    .join(PRODUCTION_FOLDER),
                merged_with: None,
                chromium_dirs: Vec::new(),
            })
        }
        Os::Windows => {
            let appdata = roots.appdata?;
            let production = appdata.join(PRODUCTION_FOLDER);
            // Sans %LOCALAPPDATA% : aucun paquet à trouver (un chemin qui n'existe pas).
            let installed = roots.local_appdata.map_or_else(
                || appdata.join("Packages").join(WINDOWS_PACKAGE_FAMILY),
                |local| {
                    local
                        .join("Packages")
                        .join(WINDOWS_PACKAGE_FAMILY)
                        .join("LocalCache")
                        .join("Roaming")
                        .join(PRODUCTION_FOLDER)
                },
            );
            // Le dossier d'origine d'Electron : dans le paquet (à côté du profil), ou dans le vrai %APPDATA%.
            let beside = installed.parent().map(|roaming| roaming.join(ELECTRON_APP_NAME));
            let chromium_dirs = [Some(installed.clone()), beside, Some(appdata.join(ELECTRON_APP_NAME))]
                .into_iter()
                .flatten()
                .collect();
            Some(Dirs {
                trial: appdata.join(TRIAL_FOLDER),
                installed,
                merged_with: Some(production.clone()),
                production,
                chromium_dirs,
            })
        }
        Os::Linux => {
            let base = roots
                .xdg_data
                .map(Path::to_path_buf)
                .or_else(|| roots.home.map(|home| home.join(".local").join("share")))?;
            let production = base.join(PRODUCTION_FOLDER);
            let config = roots
                .xdg_config
                .map(Path::to_path_buf)
                .or_else(|| roots.home.map(|home| home.join(".config")));
            let chromium_dirs = [
                config.map(|config| config.join(ELECTRON_APP_NAME)),
                Some(production.clone()),
            ]
            .into_iter()
            .flatten()
            .collect();
            Some(Dirs {
                trial: base.join(TRIAL_FOLDER),
                installed: production.clone(),
                production,
                merged_with: None,
                chromium_dirs,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mac_dev_sees_the_container_of_the_store_app() {
        let got = dirs(
            Os::Mac,
            Roots {
                home: Some(Path::new("/Users/d")),
                ..Roots::default()
            },
        )
        .expect("dossiers");
        // Les trois chemins de `run.sh` du 01/12, au caractère près.
        assert_eq!(
            got.trial,
            Path::new("/Users/d/Library/Application Support/com.tentacle.media.gpui-essai")
        );
        assert_eq!(
            got.installed,
            Path::new(
                "/Users/d/Library/Containers/com.tentacle.mobile/Data/Library/Application Support/com.tentacle.media"
            )
        );
        assert_eq!(
            got.production,
            Path::new("/Users/d/Library/Application Support/com.tentacle.media")
        );
        assert_eq!(got.merged_with, None);
        assert!(got.chromium_dirs.is_empty(), "macOS regarde les processus");
    }

    #[test]
    fn the_windows_dev_sees_the_private_folder_of_the_package() {
        let got = dirs(
            Os::Windows,
            Roots {
                appdata: Some(Path::new("/c/Users/d/AppData/Roaming")),
                local_appdata: Some(Path::new("/c/Users/d/AppData/Local")),
                ..Roots::default()
            },
        )
        .expect("dossiers");
        assert_eq!(
            got.trial,
            Path::new("/c/Users/d/AppData/Roaming/com.tentacle.media.gpui-essai")
        );
        assert_eq!(
            got.installed,
            Path::new(
                "/c/Users/d/AppData/Local/Packages/DamienROUGE.Tentacle_nc896ct3kqbem/LocalCache/Roaming/com.tentacle.media"
            )
        );
        assert_eq!(
            got.merged_with.as_deref(),
            Some(Path::new("/c/Users/d/AppData/Roaming/com.tentacle.media"))
        );
        assert_eq!(Some(got.production), got.merged_with);
        assert_eq!(
            got.chromium_dirs,
            [
                "/c/Users/d/AppData/Local/Packages/DamienROUGE.Tentacle_nc896ct3kqbem/LocalCache/Roaming/com.tentacle.media",
                "/c/Users/d/AppData/Local/Packages/DamienROUGE.Tentacle_nc896ct3kqbem/LocalCache/Roaming/Tentacle TV",
                "/c/Users/d/AppData/Roaming/Tentacle TV",
            ]
            .map(PathBuf::from)
        );
    }

    #[test]
    fn linux_has_one_folder_for_the_installed_app_and_the_dev() {
        let home = Roots {
            home: Some(Path::new("/home/d")),
            ..Roots::default()
        };
        let got = dirs(Os::Linux, home).expect("dossiers");
        assert_eq!(got.production, Path::new("/home/d/.local/share/com.tentacle.media"));
        assert_eq!(got.installed, got.production);
        assert_eq!(
            got.trial,
            Path::new("/home/d/.local/share/com.tentacle.media.gpui-essai")
        );
        // Le verrou d'instance d'Electron vit dans son dossier d'ORIGINE, pas dans son profil.
        assert_eq!(
            got.chromium_dirs,
            ["/home/d/.config/Tentacle TV", "/home/d/.local/share/com.tentacle.media"].map(PathBuf::from)
        );
        // XDG_DATA_HOME et XDG_CONFIG_HOME l'emportent sur HOME.
        let xdg = Roots {
            xdg_data: Some(Path::new("/data")),
            xdg_config: Some(Path::new("/config")),
            ..home
        };
        let got = dirs(Os::Linux, xdg).expect("dossiers");
        assert_eq!(got.installed, Path::new("/data/com.tentacle.media"));
        assert_eq!(
            got.chromium_dirs,
            ["/config/Tentacle TV", "/data/com.tentacle.media"].map(PathBuf::from)
        );
    }

    #[test]
    fn without_a_root_there_is_no_folder() {
        for os in [Os::Mac, Os::Windows, Os::Linux] {
            assert_eq!(dirs(os, Roots::default()), None);
        }
    }
}
