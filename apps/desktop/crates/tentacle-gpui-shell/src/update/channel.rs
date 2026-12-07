//! Le CANAL de cette installation — comment elle se met à jour :
//!
//! - hors boutique : l'app se remplace elle-même (paquet `.app` signé Developer ID,
//!   AppImage, dossier par utilisateur de Windows) ;
//! - boutique (`TENTACLE_UPDATE_MANAGED_BY=mac-app-store|microsoft-store`, à la
//!   compilation) : le bouton ouvre la fiche. Sous macOS, le REÇU tranche à l'exécution (K-13) :
//!   un build du canal `dev` venu de TestFlight se met à jour par TestFlight, le même binaire
//!   venu de l'App Store n'en entend jamais parler (règle : `tentacle-core` `store_origin.rs`) ;
//! - gestionnaire de paquets (`deb|rpm|pacman`) : l'écran dit comment. Sous Linux, l'EXÉCUTION
//!   tranche (07/12, contrat des paquets) : `$APPIMAGE` posé → l'AppImage se remplace ; sinon le
//!   fichier `<dossier de l'exécutable>/../share/tentacle/managed-by` que porte chaque paquet ; sinon
//!   la valeur compilée. Un même binaire sert ainsi l'AppImage et les trois paquets ;
//! - hors boutique mais impossible ICI (dossier protégé, app lancée depuis l'image
//!   disque, « transloquée ») : l'écran dit comment, sans rien télécharger.

use std::path::{Path, PathBuf};

use tentacle_core::app_update::kinds::InstallChannel;
use tentacle_core::app_update::store_origin::{AppleOrigin, reads_public_listing, store_of};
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
    /// Un binaire du canal `dev` installé par l'APP STORE : il lit la liste publique des boutiques,
    /// jamais le flux de développement (K-13).
    pub public_listing: bool,
}

/// Le canal, d'après ce qui est compilé et ce que l'installation permet (pur).
pub fn channel_of(managed: Option<&str>, install: Result<&Install, Why>, helper: &Path) -> InstallChannel {
    match managed.unwrap_or_default() {
        store @ ("mac-app-store" | "microsoft-store" | "testflight") => InstallChannel::Store {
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

/// Le fichier que chaque paquet de gestionnaire pose (`/opt/tentacle-tv/usr/share/tentacle/managed-by`,
/// une ligne : `deb`, `rpm` ou `pacman`), d'après l'exécutable (`/opt/tentacle-tv/usr/bin/tentacle`).
pub fn marker_path(exe: &Path) -> Option<PathBuf> {
    let up = exe.parent()?.parent()?;
    Some(up.join("share").join("tentacle").join("managed-by"))
}

/// Qui gère une installation LINUX, à l'exécution (pur) : une AppImage se remplace toujours
/// elle-même (même compilée `deb` : les paquets des crans test et store d'avant le 07/12) ; sinon
/// le mot du fichier `managed-by` s'il est connu ; sinon la valeur compilée. Un fichier illisible
/// ou un mot inconnu ne compte pas.
pub fn linux_managed<'a>(appimage: bool, marker: Option<&'a str>, compiled: Option<&'a str>) -> Option<&'a str> {
    if appimage {
        return None;
    }
    match marker.map(str::trim) {
        Some(format @ ("deb" | "rpm" | "pacman")) => Some(format),
        _ => compiled,
    }
}

/// D'où vient l'installation : le reçu de son paquet (macOS) ; ailleurs, ou sans paquet, aucun reçu.
fn origin_of(bundle: Option<&Path>) -> AppleOrigin {
    #[cfg(target_os = "macos")]
    if let Some(app) = bundle {
        let receipt = tentacle_updater::receipt::bundle_receipt_environment(app);
        return tentacle_core::app_update::store_origin::apple_origin(receipt.as_deref());
    }
    let _ = bundle;
    AppleOrigin::NoReceipt
}

/// `feed_channel` : le canal du flux compilé (« dev » : le build compte).
pub fn here(feed_channel: &str) -> Here {
    let exe = std::env::current_exe().unwrap_or_default();
    let helper = exe.with_file_name(HELPER_NAME);
    let appimage = std::env::var_os("APPIMAGE")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let marker = if cfg!(target_os = "linux") {
        marker_path(&exe).and_then(|path| std::fs::read_to_string(path).ok())
    } else {
        None
    };
    let compiled = option_env!("TENTACLE_UPDATE_MANAGED_BY");
    let declared = if cfg!(target_os = "linux") {
        linux_managed(appimage.is_some(), marker.as_deref(), compiled)
    } else {
        compiled
    };
    let install = Install::detect(&exe, appimage.as_deref());
    let origin = origin_of(install.as_ref().ok().map(|install| install.app.as_path()));
    let managed = declared.map(|managed| store_of(managed, origin, feed_channel));
    if managed != declared {
        eprintln!("[update] build de test (reçu : {origin:?}) : mis à jour par TestFlight");
    }
    let channel = channel_of(managed, install.as_ref().map_err(|why| *why), &helper);
    let package = match &channel {
        InstallChannel::PackageManager { format } => format.as_str(),
        _ => "",
    };
    Here {
        public_listing: declared.is_some_and(|managed| reads_public_listing(managed, origin, feed_channel)),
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
        assert_eq!(
            of(Some("testflight")),
            InstallChannel::Store {
                store: "testflight".into()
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

    /// Le contrat du 07/12 : `$APPIMAGE` d'abord, puis le fichier du paquet, puis la compilation.
    #[test]
    fn linux_decides_at_run_time_and_the_archive_key_follows() {
        let key = |managed: Option<&str>| platform_key("linux", "x86_64", managed.unwrap_or_default());
        let cases = [
            // (APPIMAGE posé, fichier managed-by, compilé) → géré par
            (true, None, None, None),
            (true, None, Some("deb"), None),
            (true, Some("rpm"), Some("deb"), None),
            (false, Some("deb\n"), None, Some("deb")),
            (false, Some("rpm"), None, Some("rpm")),
            (false, Some(" pacman \n"), Some("deb"), Some("pacman")),
            (false, Some("snap"), Some("deb"), Some("deb")),
            (false, Some(""), None, None),
            (false, None, Some("deb"), Some("deb")),
            (false, None, None, None),
        ];
        for (appimage, marker, compiled, expected) in cases {
            assert_eq!(
                linux_managed(appimage, marker, compiled),
                expected,
                "{appimage} {marker:?} {compiled:?}"
            );
        }
        assert_eq!(key(linux_managed(true, None, Some("deb"))), "linux-x86_64-appimage");
        assert_eq!(key(linux_managed(false, Some("deb"), None)), "linux-x86_64-deb");
        assert_eq!(key(linux_managed(false, Some("rpm\n"), None)), "linux-x86_64-rpm");
        assert_eq!(key(linux_managed(false, Some("pacman"), None)), "linux-x86_64-pacman");
        assert_eq!(key(linux_managed(false, None, None)), "linux-x86_64-appimage");
    }

    #[test]
    fn the_marker_sits_in_the_package_share_folder() {
        assert_eq!(
            marker_path(Path::new("/opt/tentacle-tv/usr/bin/tentacle")),
            Some(PathBuf::from("/opt/tentacle-tv/usr/share/tentacle/managed-by"))
        );
        assert_eq!(marker_path(Path::new("tentacle")), None);
    }

    #[test]
    fn a_marked_package_is_a_package_manager_channel() {
        let helper = Path::new("/nulle/part/tentacle-update");
        let managed = linux_managed(false, Some("pacman\n"), None);
        assert_eq!(
            channel_of(managed, Err("not-appimage"), helper),
            InstallChannel::PackageManager {
                format: "pacman".into()
            }
        );
        let appimage = Install::new(Path::new("/nulle/part/Tentacle.AppImage"), Path::new(""));
        // Une AppImage compilée `deb` (crans test et store d'avant) redevient une app qui se remplace :
        // ici, dans un dossier sans droit d'écriture, ce que l'installation permet.
        let appimage_channel = channel_of(linux_managed(true, None, Some("deb")), Ok(&appimage), helper);
        assert_eq!(
            appimage_channel,
            InstallChannel::Manual {
                why: "not-writable".into()
            }
        );
    }
}
