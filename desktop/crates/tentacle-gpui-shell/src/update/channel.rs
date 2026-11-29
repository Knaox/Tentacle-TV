//! Le CANAL de cette installation — comment elle se met à jour :
//!
//! - hors boutique : l'app se remplace elle-même (paquet `.app` signé Developer ID,
//!   AppImage, dossier par utilisateur de Windows) ;
//! - boutique (`TENTACLE_UPDATE_MANAGED_BY=mac-app-store|microsoft-store`, à la
//!   compilation) : le bouton ouvre la fiche ;
//! - gestionnaire de paquets (`…=deb|rpm|pacman`) : l'écran dit comment ;
//! - hors boutique mais impossible ICI (dossier protégé, app lancée depuis l'image
//!   disque, « transloquée ») : l'écran dit comment, sans rien télécharger.

use std::path::{Path, PathBuf};

use tentacle_core::app_update::kinds::InstallChannel;
use tentacle_updater::layout::{HELPER_NAME, Install, Why, platform_key};

/// Ce que l'app sait d'elle-même au lancement.
pub struct Here {
    pub channel: InstallChannel,
    /// La clé de son archive dans le manifeste.
    pub platform_key: String,
    /// L'installation à remplacer (canal hors boutique seulement).
    pub install: Option<Install>,
    /// L'assistant livré à côté de l'exécutable.
    pub helper: PathBuf,
    /// Ce qui porte la version et l'identité de l'app (le paquet `.app` de macOS), quel que soit le canal.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub bundle: Option<PathBuf>,
}

/// Le canal, d'après ce qui est compilé et ce que l'installation permet (pur).
pub fn channel_of(managed: Option<&str>, install: Result<&Install, Why>, helper: &Path) -> InstallChannel {
    match managed.unwrap_or_default() {
        store @ ("mac-app-store" | "microsoft-store") => InstallChannel::Store {
            store: store.to_owned(),
        },
        format @ ("deb" | "rpm" | "pacman") => InstallChannel::PackageManager {
            format: format.to_owned(),
        },
        _ => match install.and_then(|install| install.can_self_replace(helper)) {
            Ok(()) => InstallChannel::SelfReplace,
            Err(why) => InstallChannel::Manual { why: why.to_owned() },
        },
    }
}

pub fn here() -> Here {
    let managed = option_env!("TENTACLE_UPDATE_MANAGED_BY");
    let exe = std::env::current_exe().unwrap_or_default();
    let helper = exe.with_file_name(HELPER_NAME);
    let appimage = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let install = Install::detect(&exe, appimage.as_deref());
    let channel = channel_of(managed, install.as_ref().map_err(|why| *why), &helper);
    let package = match &channel {
        InstallChannel::PackageManager { format } => format.as_str(),
        _ => "",
    };
    Here {
        bundle: install.as_ref().ok().map(|install| install.app.clone()),
        platform_key: platform_key(std::env::consts::OS, tentacle_updater::layout::machine_arch(), package),
        install: install.ok().filter(|_| channel == InstallChannel::SelfReplace),
        channel,
        helper,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_compiled_channel_wins_and_a_protected_folder_is_manual() {
        let helper = Path::new("/nulle/part/tentacle-update");
        let install = Install::new(Path::new("/nulle/part/Tentacle.app"), Path::new("x"));
        let of = |managed| channel_of(managed, Ok(&install), helper);
        assert_eq!(
            of(Some("mac-app-store")),
            InstallChannel::Store {
                store: "mac-app-store".into()
            }
        );
        assert_eq!(
            of(Some("microsoft-store")),
            InstallChannel::Store {
                store: "microsoft-store".into()
            }
        );
        assert_eq!(of(Some("rpm")), InstallChannel::PackageManager { format: "rpm".into() });
        // Rien de compilé, ou un mot inconnu : ce que l'installation permet.
        for managed in [None, Some("autre")] {
            assert_eq!(
                of(managed),
                InstallChannel::Manual {
                    why: "not-writable".into()
                }
            );
        }
        let none = channel_of(None, Err("not-appimage"), helper);
        assert_eq!(
            none,
            InstallChannel::Manual {
                why: "not-appimage".into()
            }
        );
    }
}
