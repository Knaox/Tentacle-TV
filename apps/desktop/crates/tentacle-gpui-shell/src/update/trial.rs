//! Le DÉBUT d'un lancement, pour la mise à jour : la période d'essai — la version posée
//! a-t-elle été abandonnée (on le dit), ne démarre-t-elle pas (retour arrière), ou tient-elle ?

use tentacle_client::Client;
use tentacle_core::app_update::AppUpdateIntent;

use super::install::{Installer, set_on_trial};

pub async fn begin(client: &Client, installer: Option<&Installer>, current: &str) {
    let Some(installer) = installer else { return };
    // Le premier lancement d'un paquet tout juste posé : l'écran le dira (`fresh`, `update_ui`).
    if installer.just_installed(current) {
        super::fresh::mark_just_installed();
    }
    match installer.check_probation(current) {
        Err(version) => {
            eprintln!("[update] {version} abandonnée : retour à {current}");
            let _ = client.ask(AppUpdateIntent::RolledBack { version }).await;
        }
        // L'assistant remet l'ancienne copie dès que ce processus est sorti.
        Ok(false) => std::process::exit(0),
        Ok(true) => set_on_trial(Some((installer.clone(), current.to_owned()))),
    }
}
