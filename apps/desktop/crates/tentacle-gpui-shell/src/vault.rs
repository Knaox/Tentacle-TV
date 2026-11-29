//! Le COFFRE des jetons du bureau GPUI (repris du bureau Blitz, `tentacle-desktop/src/host/vault.rs`).
//!
//! - macOS : le vrai Trousseau (`security-framework`, mot de passe générique, service
//!   `tv.tentacle.desktop`, compte = la clé, jamais synchronisé par iCloud — contrat de
//!   `comptes`, `besoins/bureau-natif.md`), dans l'app EMPAQUETÉE et signée ;
//! - un binaire de développement (`cargo run`, `run-desktop.sh`) : un fichier 0600 du
//!   dossier de données (`apps/desktop/run.sh`, les bancs). Raison : le Trousseau lie l'accès d'un
//!   élément à la signature du binaire qui l'a créé, et chaque recompilation (signature ad hoc
//!   nouvelle) ferait surgir une demande de mot de passe du système — `TENTACLE_VAULT=keychain` le force,
//!   `TENTACLE_VAULT=file` force le fichier, `TENTACLE_VAULT=memory` le garde en mémoire
//!   (bancs : rien sur le disque, rien dans le Trousseau) ;
//! - Windows : le Gestionnaire d'identifiants — PAS ENCORE porté ici (le fichier 0600) ;
//! - Linux : le fichier 0600 pour l'instant (Secret Service : à porter, D-Bus).
//!
//! ⚠️ Ces valeurs sont des jetons : jamais journalisées.

use std::path::PathBuf;
use std::rc::Rc;

use tentacle_client::bridge::KeyValue;

use crate::store::FileStore;

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const KEYCHAIN_SERVICE: &str = "tv.tentacle.desktop";

/// Où vit le coffre de ce lancement (règle pure, testée).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VaultKind {
    Keychain,
    File,
    Memory,
}

pub fn vault_kind(os_is_macos: bool, packaged: bool, forced: Option<&str>) -> VaultKind {
    match forced {
        Some("keychain") if os_is_macos => VaultKind::Keychain,
        Some("file") => VaultKind::File,
        Some("memory") => VaultKind::Memory,
        _ if os_is_macos && packaged => VaultKind::Keychain,
        _ => VaultKind::File,
    }
}

/// Vrai si l'exécutable vit dans un paquet `.app` (« …/X.app/Contents/MacOS/x »).
pub fn running_packaged() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.ends_with("Contents/MacOS")))
        .unwrap_or(false)
}

/// Le coffre de ce lancement ; `in_memory` : un banc (`TENTACLE_VAULT=memory`).
pub fn open(data_dir: &std::path::Path, in_memory: bool) -> Rc<dyn KeyValue> {
    let forced = if in_memory {
        Some("memory".to_owned())
    } else {
        std::env::var("TENTACLE_VAULT").ok()
    };
    match vault_kind(cfg!(target_os = "macos"), running_packaged(), forced.as_deref()) {
        #[cfg(target_os = "macos")]
        VaultKind::Keychain => Rc::new(Keychain {
            service: KEYCHAIN_SERVICE.to_owned(),
        }),
        VaultKind::Memory => Rc::new(tentacle_client::bridge::MemoryStore::default()),
        _ => Rc::new(FileStore::open(file_path(data_dir))),
    }
}

fn file_path(data_dir: &std::path::Path) -> PathBuf {
    data_dir.join("tentacle-vault.json")
}

#[cfg(target_os = "macos")]
pub struct Keychain {
    pub service: String,
}

#[cfg(target_os = "macos")]
impl KeyValue for Keychain {
    fn get(&self, key: &str) -> Result<Option<String>, &'static str> {
        use security_framework::passwords::get_generic_password;
        // `errSecItemNotFound` : la clé n'existe pas.
        const NOT_FOUND: i32 = -25300;
        match get_generic_password(&self.service, key) {
            Ok(bytes) => String::from_utf8(bytes).map(Some).map_err(|_| "failed"),
            Err(error) if error.code() == NOT_FOUND => Ok(None),
            Err(_) => Err("failed"),
        }
    }

    fn set(&self, key: &str, value: &str) -> Result<(), &'static str> {
        use security_framework::passwords::set_generic_password_options;
        use security_framework::passwords_options::PasswordOptions;
        let mut options = PasswordOptions::new_generic_password(&self.service, key);
        // Jamais dans le trousseau iCloud : un jeton reste sur CET appareil.
        options.set_access_synchronized(Some(false));
        set_generic_password_options(value.as_bytes(), options).map_err(|_| "failed")
    }

    fn remove(&self, key: &str) -> Result<(), &'static str> {
        const NOT_FOUND: i32 = -25300;
        match security_framework::passwords::delete_generic_password(&self.service, key) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == NOT_FOUND => Ok(()),
            Err(_) => Err("failed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keychain_is_for_the_packaged_mac_app() {
        assert_eq!(vault_kind(true, true, None), VaultKind::Keychain);
        assert_eq!(vault_kind(true, false, None), VaultKind::File);
        assert_eq!(vault_kind(true, false, Some("keychain")), VaultKind::Keychain);
        assert_eq!(vault_kind(true, true, Some("file")), VaultKind::File);
        assert_eq!(vault_kind(false, true, Some("keychain")), VaultKind::File);
        assert_eq!(vault_kind(true, true, Some("memory")), VaultKind::Memory);
    }

    /// Le VRAI Trousseau : un élément écrit, relu, retiré (service propre au test).
    /// Coupé par défaut (il touche le trousseau de session) : `TENTACLE_KEYCHAIN_TEST=1`.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_real_keychain_round_trips() {
        if std::env::var("TENTACLE_KEYCHAIN_TEST").is_err() {
            return;
        }
        let vault = Keychain {
            service: format!("tv.tentacle.desktop.test-{}", std::process::id()),
        };
        assert_eq!(vault.get("tentacle_test").unwrap(), None);
        vault.set("tentacle_test", "jeton-factice-de-test").unwrap();
        vault.set("tentacle_test", "jeton-factice-2").unwrap();
        assert_eq!(vault.get("tentacle_test").unwrap().as_deref(), Some("jeton-factice-2"));
        vault.remove("tentacle_test").unwrap();
        vault.remove("tentacle_test").unwrap();
        assert_eq!(vault.get("tentacle_test").unwrap(), None);
    }
}
