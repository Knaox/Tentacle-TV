//! Le BANC des mises à jour, par fichiers — actif SEULEMENT face à un flux en boucle
//! locale (`Feed::local` : la clé de test, jamais un paquet livré). Le canal de banc du
//! bureau n'a ni clic ni lecture de page : ici, la vue du moteur est écrite à chaque
//! changement, et un geste déposé est lu puis joué comme un clic.
//!
//!   <données>/update/view.json   la vue (`AppUpdateView`), réécrite à chaque changement
//!   <données>/update/act.json    `{"kind":"install","route":"/x"}` — une `AppUpdateAction`,
//!                                lue, effacée, jouée
//!   <données>/update/opened.txt  la dernière adresse que l'app aurait ouverte (fiche d'une
//!                                boutique, page) : le banc n'ouvre jamais l'App Store

use std::path::Path;

use tentacle_core::app_update::AppUpdateAction;
use tentacle_core::app_update::view::AppUpdateView;
use tentacle_updater::state::write_file_atomic;

pub fn write_view(state_dir: &Path, view: &AppUpdateView) {
    if let Ok(text) = serde_json::to_vec_pretty(view) {
        let _ = write_file_atomic(&state_dir.join("view.json"), &text);
    }
}

/// Le geste déposé, s'il y en a un (le fichier est effacé avant d'être joué).
pub fn take_action(state_dir: &Path) -> Option<AppUpdateAction> {
    let file = state_dir.join("act.json");
    let text = std::fs::read(&file).ok()?;
    let _ = std::fs::remove_file(&file);
    serde_json::from_slice(&text).ok()
}

/// Le banc n'ouvre rien : il note ce que le bouton aurait ouvert (`opened.txt`).
pub fn record_open(state_dir: &Path, url: &str) {
    let _ = write_file_atomic(&state_dir.join("opened.txt"), url.as_bytes());
}
