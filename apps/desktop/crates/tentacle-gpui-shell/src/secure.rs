//! Les clés SECRÈTES du stockage de l'app vont au COFFRE (Trousseau, Gestionnaire
//! d'identifiants), jamais dans `tentacle-store.json`.
//!
//! Le moteur range la session sous les clés d'aujourd'hui, par le STOCKAGE de l'app
//! (`session/store.rs` : `tentacle_token`…) : c'est à l'hôte de mettre au coffre celles
//! qui portent un secret. La même liste que le mobile (`RNStorageAdapter.ts`,
//! `SECURE_KEYS`) : le jeton de la session active, les identifiants de
//! ré-authentification, la session personnelle mise de côté pendant un profil — et le
//! jeton de l'administrateur mis de côté pendant « voir en tant que » (S-21).
//!
//! Une valeur laissée en clair par un lancement d'avant passe au coffre à sa première
//! lecture, et quitte le fichier.
//!
//! ⚠️ Ces noms traversent : ils ne se renomment jamais.

use std::rc::Rc;

use tentacle_client::bridge::KeyValue;

/// Les clés qui portent un secret : `SECURE_KEYS` du mobile, et le jeton de l'administrateur
/// mis de côté pendant « voir en tant que » (`session/impersonation.rs`, S-21).
pub const SECRET_KEYS: [&str; 4] = [
    "tentacle_token",
    "tentacle_credentials",
    "tentacle_account_session",
    "tentacle_admin_token",
];

fn is_secret(key: &str) -> bool {
    SECRET_KEYS.contains(&key)
}

/// Le stockage de l'app vu par le moteur : le fichier pour tout, sauf les secrets.
pub struct SecureStore {
    pub storage: Rc<dyn KeyValue>,
    pub vault: Rc<dyn KeyValue>,
}

impl KeyValue for SecureStore {
    fn get(&self, key: &str) -> Result<Option<String>, &'static str> {
        if !is_secret(key) {
            return self.storage.get(key);
        }
        if let Some(value) = self.vault.get(key)? {
            return Ok(Some(value));
        }
        // Un secret laissé en clair par un lancement d'avant : au coffre, puis hors du fichier.
        let Some(plain) = self.storage.get(key)? else {
            return Ok(None);
        };
        self.vault.set(key, &plain)?;
        self.storage.remove(key)?;
        Ok(Some(plain))
    }

    fn set(&self, key: &str, value: &str) -> Result<(), &'static str> {
        if !is_secret(key) {
            return self.storage.set(key, value);
        }
        self.vault.set(key, value)?;
        // Jamais deux copies : une ancienne valeur en clair s'en va.
        self.storage.remove(key)
    }

    fn remove(&self, key: &str) -> Result<(), &'static str> {
        if !is_secret(key) {
            return self.storage.remove(key);
        }
        self.vault.remove(key)?;
        self.storage.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tentacle_client::bridge::MemoryStore;

    fn store() -> (SecureStore, Rc<MemoryStore>, Rc<MemoryStore>) {
        let storage = Rc::new(MemoryStore::default());
        let vault = Rc::new(MemoryStore::default());
        let secure = SecureStore {
            storage: storage.clone(),
            vault: vault.clone(),
        };
        (secure, storage, vault)
    }

    #[test]
    fn a_secret_goes_to_the_vault_never_to_the_file() {
        let (secure, storage, vault) = store();
        for key in SECRET_KEYS {
            secure.set(key, "jeton-factice").unwrap();
            assert_eq!(storage.get(key).unwrap(), None, "{key} ne va jamais dans le fichier");
            assert_eq!(vault.get(key).unwrap().as_deref(), Some("jeton-factice"));
            assert_eq!(secure.get(key).unwrap().as_deref(), Some("jeton-factice"));
            secure.remove(key).unwrap();
            assert_eq!(vault.get(key).unwrap(), None);
        }
    }

    /// S-21 : « voir en tant que » met de côté le jeton de l'ADMINISTRATEUR
    /// (`session/impersonation.rs`, par le stockage de l'app) — jamais en clair.
    #[test]
    fn the_admin_token_set_aside_is_a_secret() {
        let (secure, storage, vault) = store();
        secure.set("tentacle_admin_token", "jeton-admin-factice").unwrap();
        assert_eq!(
            storage.get("tentacle_admin_token").unwrap(),
            None,
            "jamais dans le fichier"
        );
        assert_eq!(
            vault.get("tentacle_admin_token").unwrap().as_deref(),
            Some("jeton-admin-factice")
        );
    }

    #[test]
    fn the_rest_stays_in_the_file() {
        let (secure, storage, vault) = store();
        secure.set("tentacle_user", "{\"Id\":\"u\"}").unwrap();
        secure.set("tentacle_server_url", "http://serveur.test").unwrap();
        assert_eq!(storage.get("tentacle_user").unwrap().as_deref(), Some("{\"Id\":\"u\"}"));
        assert_eq!(vault.get("tentacle_user").unwrap(), None);
        assert_eq!(vault.get("tentacle_server_url").unwrap(), None);
    }

    #[test]
    fn a_plain_secret_from_before_moves_to_the_vault() {
        let (secure, storage, vault) = store();
        storage.set("tentacle_token", "jeton-d-avant").unwrap();
        assert_eq!(secure.get("tentacle_token").unwrap().as_deref(), Some("jeton-d-avant"));
        assert_eq!(
            storage.get("tentacle_token").unwrap(),
            None,
            "le fichier ne le garde plus"
        );
        assert_eq!(vault.get("tentacle_token").unwrap().as_deref(), Some("jeton-d-avant"));
    }

    #[test]
    fn writing_a_secret_drops_an_old_plain_copy() {
        let (secure, storage, _) = store();
        storage.set("tentacle_token", "vieux").unwrap();
        secure.set("tentacle_token", "neuf").unwrap();
        assert_eq!(storage.get("tentacle_token").unwrap(), None);
        assert_eq!(secure.get("tentacle_token").unwrap().as_deref(), Some("neuf"));
    }
}
