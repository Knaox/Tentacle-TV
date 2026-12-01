//! Les SERVICES D'HÔTE que le moteur demande au bureau (`tentacle_client::bridge`) : le stockage
//! de l'app (fichier), le coffre, l'identité de l'appareil, le tri du texte.
//!
//! Le coffre : le Trousseau de macOS dans l'app EMPAQUETÉE, un fichier 0600 en développement, la
//! mémoire au banc (`vault.rs`). Le tri reste simple (le tri ICU : à porter).
//!
//! ⚠️ Ces valeurs portent des jetons : rien ici ne se journalise.
use std::path::Path;
use std::rc::Rc;

use serde_json::Value;
use tentacle_client::bridge::{AppBridge, KeyValue, PlainCollator};
use tentacle_core::host::{DeviceInfo, Platform};

use crate::launch::Launch;
use crate::secure::SecureStore;
use crate::store::FileStore;

/// La version du bureau (`versions.json` → `desktop`, lue à la compilation).
pub const APP_VERSION: &str = env!("TENTACLE_DESKTOP_VERSION");

/// Ce que le bureau annonce à Jellyfin — À L'IDENTIQUE du bureau CEF (`Desktop`,
/// `Tentacle TV - Desktop`) : les sessions de l'administration restent les mêmes.
pub fn device_info() -> DeviceInfo {
    DeviceInfo {
        platform: Platform::Desktop,
        device_name: "Desktop".to_owned(),
        client_name: "Tentacle TV - Desktop".to_owned(),
        app_version: APP_VERSION.to_owned(),
    }
}

/// Les paires d'une session de banc (`{ server, token, user, storage }`) : les clés de la session
/// du moteur, plus les clés d'appareil `tentacle_*` données telles quelles. PUR, testé.
pub fn bench_session_entries(text: &str) -> Vec<(String, String)> {
    let Ok(Value::Object(session)) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(server) = session.get("server").and_then(Value::as_str) {
        out.push(("tentacle_server_url".to_owned(), server.to_owned()));
    }
    if let Some(token) = session.get("token").and_then(Value::as_str) {
        out.push(("tentacle_token".to_owned(), token.to_owned()));
    }
    if let Some(user) = session.get("user").filter(|user| user.is_object()) {
        out.push(("tentacle_user".to_owned(), user.to_string()));
    }
    if let Some(Value::Object(storage)) = session.get("storage") {
        for (key, value) in storage.iter().filter(|(key, _)| key.starts_with("tentacle_")) {
            out.push((
                key.clone(),
                value.as_str().map_or_else(|| value.to_string(), str::to_owned),
            ));
        }
    }
    out
}

/// Le stockage de l'app prêté au kit (`device::get` : les réglages de l'appareil). Les secrets
/// n'y passent pas : `SecureStore` les envoie au coffre, et aucun écran ne lit une clé de jeton.
pub struct AppStorage(pub Rc<dyn KeyValue>);

impl tentacle_gpui_kit::device::DeviceStore for AppStorage {
    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key).ok().flatten()
    }

    fn set(&self, key: &str, value: &str) {
        let _ = self.0.set(key, value);
    }

    fn remove(&self, key: &str) {
        let _ = self.0.remove(key);
    }
}

/// Les services d'hôte de ce lancement, sur son dossier de données.
pub fn bridge(launch: &Launch) -> AppBridge {
    let dir: &Path = &launch.data_dir;
    let file: Rc<dyn KeyValue> = Rc::new(FileStore::open(dir.join("tentacle-store.json")));
    // Le Trousseau dans l'app empaquetée ; le fichier 0600 en développement ; la mémoire au banc.
    let vault: Rc<dyn KeyValue> = crate::vault::open(dir, launch.vault_in_memory);
    // Les secrets du stockage (le jeton de session…) vont au coffre, jamais au fichier.
    let storage: Rc<dyn KeyValue> = Rc::new(SecureStore {
        storage: file,
        vault: vault.clone(),
    });
    // Banc : la session posée AVANT que le moteur ne la restaure (jamais sans la variable).
    if let Some(text) = launch
        .bench_session
        .as_ref()
        .and_then(|path| std::fs::read_to_string(path).ok())
    {
        for (key, value) in bench_session_entries(&text) {
            let _ = storage.set(&key, &value);
        }
    }
    // Ce que savait l'app d'avant (Electron, la 1.50 du dossier d'essai), une fois, AVANT que le
    // moteur ne relise la session et que l'appareil ne relise ses réglages (J-1, J-2).
    crate::profile_import::run(dir, storage.as_ref(), launch.fresh);
    AppBridge {
        storage,
        vault: Some(vault),
        device: device_info(),
        collator: Rc::new(PlainCollator),
    }
}

#[cfg(test)]
mod tests {
    use super::bench_session_entries;

    #[test]
    fn the_session_and_the_device_keys_only() {
        let text = r#"{"server":"http://192.0.2.1:3001","token":"jeton-factice","user":{"Id":"u","Name":"Banc"},
            "storage":{"tentacle_language":"fr","autre":"x"}}"#;
        let got = bench_session_entries(text);
        assert!(got.contains(&("tentacle_token".into(), "jeton-factice".into())));
        assert!(got.contains(&("tentacle_language".into(), "fr".into())));
        assert!(got.iter().all(|(key, _)| key.starts_with("tentacle_")));
        assert!(bench_session_entries("pas du json").is_empty());
    }
}
