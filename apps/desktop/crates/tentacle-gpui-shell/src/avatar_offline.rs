//! La PHOTO DU COMPTE hors ligne — `offline/avatarCache.ts` de la référence : en ligne, la photo
//! affichée est copiée sur le disque (`<données>/avatars/<compte>.img`) ; hors ligne, la barre et le
//! menu du compte lisent cette copie (`file://`) au lieu de retomber sur l'initiale.
//!
//! L'adresse de la copie porte sa VERSION (`?v=<date d'écriture>-<taille>`) : une nouvelle photo
//! copiée est une nouvelle adresse. Sans elle, l'adresse ne changeait jamais, et le cache des images
//! — en mémoire, et sur le disque (`spill.rs` : la clé est l'adresse, un fichier présent n'est jamais
//! réécrit) — resservait les pixels de l'ancienne photo, même après un redémarrage.
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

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

/// L'adresse d'une copie et sa version : la date de sa dernière écriture et sa taille.
fn versioned_url(path: &Path, written: SystemTime, len: u64) -> String {
    let stamp = written.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    format!("{}?v={stamp:x}-{len:x}", file_url(path))
}

/// L'adresse versionnée de la copie, si elle existe (un seul appel au système, comme avant).
fn copy_url(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok().filter(|meta| meta.is_file())?;
    Some(versioned_url(path, meta.modified().unwrap_or(UNIX_EPOCH), meta.len()))
}

/// La photo à montrer : celle du serveur en ligne ; hors ligne, la copie gardée si elle existe.
pub fn photo(cx: &App) -> Option<String> {
    let remote = session::account_photo(cx);
    if !connectivity::offline(cx) {
        return remote;
    }
    let user = session::view(cx)?.user_id;
    path_of(&user).and_then(|path| copy_url(&path)).or(remote)
}

/// Garde la copie à jour : à chaque changement de séance (en ligne), la photo est relue et écrite.
pub fn install(data_dir: PathBuf, cx: &mut App) {
    let _ = ROOT.set(data_dir.join("avatars"));
    session::observe_faces_app(cx, |cx| {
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
                write_copy(&path, &bytes);
            }
        });
    });
}

/// Écrit la copie à côté puis la renomme : jamais une copie à moitié écrite sous le bon nom (ni lue,
/// ni versionnée telle).
fn write_copy(path: &Path, bytes: &[u8]) {
    let partial = path.with_extension("part");
    if std::fs::write(&partial, bytes).is_err() || std::fs::rename(&partial, path).is_err() {
        let _ = std::fs::remove_file(&partial);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_copy_is_a_new_address() {
        let dir = std::env::temp_dir().join(format!("tentacle-avatar-offline-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dossier");
        let path = dir.join("abc.img");
        write_copy(&path, b"ancienne photo");
        let first = copy_url(&path).expect("la copie");
        assert!(first.starts_with(&file_url(&path)), "{first}");
        assert!(first.contains("?v="), "{first}");
        // Réécrite (une autre photo) : l'adresse change, le cache des images ne peut pas resservir
        // l'ancienne.
        write_copy(&path, b"nouvelle photo, plus lourde");
        assert_ne!(copy_url(&path).expect("la copie"), first);
        assert!(!path.with_extension("part").exists(), "rien ne traîne à côté");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_version_follows_the_date_and_the_size() {
        let path = Path::new("/tmp/a b.img");
        // Un multiple de 100 ns : Windows ne date pas plus finement.
        let at = UNIX_EPOCH + std::time::Duration::from_nanos(0x2a00 * 100);
        assert_eq!(versioned_url(path, at, 16), "file:///tmp/a%20b.img?v=106800-10");
        assert_ne!(versioned_url(path, at, 17), versioned_url(path, at, 16));
        assert_eq!(copy_url(Path::new("/nulle/part.img")), None, "pas de copie : rien");
    }
}
