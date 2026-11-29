//! Les RÉGLAGES des titres gardés — `SettingsDownloads.tsx` de la référence, l'API que `comptes`
//! dessine (Réglages › Téléchargements) :
//! - l'EMPLACEMENT (`downloadsLocation`) : le dossier des médias gardés, changé par un dossier choisi ;
//!   refusé tant que l'ancien garde des titres (`root-not-empty`) ou si l'on n'y écrit pas
//!   (`root-not-writable`, la cause du système dite). Pris au lancement SUIVANT (le moteur hors ligne
//!   s'ouvre sur son dossier) — écart : CEF le prend aussitôt.
//! - l'ESPACE (`downloadsSpace`) : utilisé par les titres gardés, libre sur le disque.
//! - les transferts en ARRIÈRE-PLAN (`downloads_background_get/set`) : la préférence. ⚠️ Son effet
//!   (finir les transferts fenêtre fermée) n'est PAS branché dans la coquille.
use std::path::{Path, PathBuf};

use gpui::App;
use tentacle_client::Client;
use tentacle_gpui_kit::device;

use crate::driver;

/// La clé de l'appareil qui garde le dossier choisi (absente : `<données>/downloads`).
pub const ROOT_KEY: &str = "tentacle_downloads_root";
/// La clé de l'appareil des transferts en arrière-plan (« 1 » / « 0 » ; absente : allumés, comme CEF).
pub const BACKGROUND_KEY: &str = "tentacle_downloads_background";

/// Le dossier des médias à l'ouverture du moteur : le choisi, sinon celui des données.
pub fn startup_root(data_dir: &Path, cx: &App) -> PathBuf {
    device::get(ROOT_KEY, cx)
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| data_dir.join("downloads"))
}

/// Le dossier en service (ce que montre la ligne « Emplacement »).
pub fn current_root() -> Option<PathBuf> {
    driver::disk::media_root()
}

/// Pourquoi un dossier est refusé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RootRefusal {
    /// L'ancien dossier garde encore des titres (`locationLocked`).
    NotEmpty,
    /// On n'y écrit pas ; la cause du système, si elle est connue (`locationNotWritableWhy`).
    NotWritable(Option<String>),
}

fn holds_titles(root: &Path) -> bool {
    std::fs::read_dir(root.join("media")).is_ok_and(|mut entries| entries.next().is_some())
}

fn writable(path: &Path) -> Result<(), Option<String>> {
    std::fs::create_dir_all(path).map_err(|error| Some(error.to_string()))?;
    let probe = path.join(".tentacle-ecriture");
    std::fs::write(&probe, b"ok").map_err(|error| Some(error.to_string()))?;
    let _ = std::fs::remove_file(probe);
    Ok(())
}

/// Retient un nouveau dossier (pris au prochain lancement) ; le chemin retenu, ou le refus.
pub fn set_root(path: PathBuf, cx: &App) -> Result<PathBuf, RootRefusal> {
    if current_root().is_some_and(|root| root != path && holds_titles(&root)) {
        return Err(RootRefusal::NotEmpty);
    }
    writable(&path).map_err(RootRefusal::NotWritable)?;
    device::set(ROOT_KEY, &path.to_string_lossy(), cx);
    Ok(path)
}

/// L'espace : (octets des titres gardés, octets libres sur le disque des médias).
pub async fn space(client: Client) -> (Option<i64>, Option<i64>) {
    let used = crate::ask::kept(client).await.ok().and_then(|kept| kept.used_bytes);
    (used, driver::disk::free_bytes())
}

/// Les transferts en arrière-plan : la préférence (allumée par défaut).
pub fn background(cx: &App) -> bool {
    device::get(BACKGROUND_KEY, cx).as_deref() != Some("0")
}

pub fn set_background(on: bool, cx: &App) {
    device::set(BACKGROUND_KEY, if on { "1" } else { "0" }, cx);
}

#[cfg(test)]
mod tests {
    use super::{holds_titles, writable};

    #[test]
    fn un_dossier_vide_est_libre_et_un_dossier_qui_garde_des_titres_ne_l_est_pas() {
        let dir = std::env::temp_dir().join(format!("tentacle-reglages-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(writable(&dir).is_ok());
        assert!(!holds_titles(&dir));
        std::fs::create_dir_all(dir.join("media")).unwrap();
        std::fs::write(dir.join("media").join("a.mkv"), b"x").unwrap();
        assert!(holds_titles(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
