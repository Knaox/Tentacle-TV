//! La PHOTO DU COMPTE hors ligne — `offline/avatarCache.ts` de la référence : en ligne, la photo
//! affichée est copiée sur le disque (`<données>/avatars/<compte>.img`) ; hors ligne, la barre et le
//! menu du compte lisent cette copie (`file://`) au lieu de retomber sur l'initiale.
use std::path::PathBuf;
use std::sync::OnceLock;

use gpui::App;
use tentacle_gpui_kit::images::file_url;
use tentacle_gpui_kit::{connectivity, session};

static ROOT: OnceLock<PathBuf> = OnceLock::new();
/// La dernière adresse copiée : l'état de séance change souvent, la photo rarement.
static COPIED: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn path_of(user_id: &str) -> Option<PathBuf> {
    let safe: String = user_id.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    (!safe.is_empty())
        .then(|| ROOT.get())
        .flatten()
        .map(|root| root.join(format!("{safe}.img")))
}

/// La photo à montrer : celle du serveur en ligne ; hors ligne, la copie gardée si elle existe.
pub fn photo(cx: &App) -> Option<String> {
    let remote = session::account_photo(cx);
    if !connectivity::offline(cx) {
        return remote;
    }
    let user = session::view(cx)?.user_id;
    path_of(&user)
        .filter(|path| path.is_file())
        .map(|path| file_url(&path))
        .or(remote)
}

/// Garde la copie à jour : à chaque changement de séance (en ligne), la photo est relue et écrite.
pub fn install(data_dir: PathBuf, cx: &mut App) {
    let _ = ROOT.set(data_dir.join("avatars"));
    session::observe_app(cx, |cx| {
        let (Some(url), Some(view)) = (session::account_photo(cx), session::view(cx)) else {
            return;
        };
        if connectivity::offline(cx) || url.starts_with("file://") {
            return;
        }
        let Some(path) = path_of(&view.user_id) else { return };
        {
            let mut copied = COPIED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            if copied.as_deref() == Some(url.as_str()) && path.is_file() {
                return;
            }
            *copied = Some(url.clone());
        }
        let Some(handle) = tentacle_gpui_kit::runtime::handle() else {
            return;
        };
        handle.spawn(async move {
            // Construit (jamais `reqwest::get`, qui panique sans fournisseur TLS posé).
            let Ok(client) = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(20))
                .build()
            else {
                return;
            };
            let Ok(response) = client.get(&url).send().await.and_then(|r| r.error_for_status()) else {
                return;
            };
            if let Ok(bytes) = response.bytes().await
                && !bytes.is_empty()
                && path.parent().is_some_and(|dir| std::fs::create_dir_all(dir).is_ok())
            {
                let _ = std::fs::write(&path, &bytes);
            }
        });
    });
}
