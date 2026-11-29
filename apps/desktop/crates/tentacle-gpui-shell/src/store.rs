//! Le STOCKAGE DE L'APP (clés `tentacle_*`) sur le disque : un fichier JSON du dossier
//! de données (`tentacle-store.json`, 0600), relu une fois au démarrage, réécrit de façon
//! atomique à chaque changement. Les JETONS n'y vont pas : ils vont au coffre (`vault`),
//! par `secure::SecureStore`, qui enveloppe ce fichier.
//!
//! ⚠️ Les clés traversent : mêmes NOMS et mêmes FORMATS que le web d'aujourd'hui.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use tentacle_client::bridge::KeyValue;

pub struct FileStore {
    path: PathBuf,
    values: RefCell<BTreeMap<String, String>>,
}

impl FileStore {
    /// Un fichier illisible ou absent : un stockage vide (jamais une panique).
    pub fn open(path: PathBuf) -> Self {
        let values = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<BTreeMap<String, String>>(&bytes).ok())
            .unwrap_or_default();
        Self {
            path,
            values: RefCell::new(values),
        }
    }

    fn flush(&self) -> Result<(), &'static str> {
        let text = serde_json::to_vec(&*self.values.borrow()).map_err(|_| "failed")?;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|_| "failed")?;
        }
        write_file_atomic(&self.path, &text).map_err(|_| "failed")?;
        restrict(&self.path);
        Ok(())
    }
}

/// Le fichier n'est lisible que par le compte de l'utilisateur.
fn restrict(path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    let _ = path;
}

impl KeyValue for FileStore {
    fn get(&self, key: &str) -> Result<Option<String>, &'static str> {
        Ok(self.values.borrow().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), &'static str> {
        let previous = self.values.borrow_mut().insert(key.to_owned(), value.to_owned());
        if previous.as_deref() == Some(value) {
            return Ok(());
        }
        self.flush()
    }

    fn remove(&self, key: &str) -> Result<(), &'static str> {
        if self.values.borrow_mut().remove(key).is_none() {
            return Ok(());
        }
        self.flush()
    }
}

/// Écrit le fichier d'un coup : un voisin temporaire, puis un renommage (jamais un fichier à moitié écrit).
fn write_file_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("tentacle-store-{}", std::process::id()));
        let path = dir.join("tentacle-store.json");
        let store = FileStore::open(path.clone());
        store.set("tentacle_lang", "fr").unwrap();
        store.set("tentacle_theme", "dark").unwrap();
        store.remove("tentacle_theme").unwrap();
        let again = FileStore::open(path.clone());
        assert_eq!(again.get("tentacle_lang").unwrap().as_deref(), Some("fr"));
        assert_eq!(again.get("tentacle_theme").unwrap(), None);
        std::fs::write(&path, b"{abime").unwrap();
        assert_eq!(FileStore::open(path).get("tentacle_lang").unwrap(), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
