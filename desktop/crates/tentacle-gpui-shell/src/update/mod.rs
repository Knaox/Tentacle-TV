//! LA MISE À JOUR du bureau GPUI, côté PLATEFORME (repris tel quel du bureau Rust d'avant,
//! `ui/crates/tentacle-desktop/src/update/`) : contrôler le flux signé, télécharger et
//! vérifier l'archive, la préparer à côté de l'app, la poser et RELANCER.
//!
//! - la RÈGLE (rien, proposer, insister, bloquer ; ce que fait le bouton) est dans le
//!   moteur : `tentacle-core` `app_update/` — ce module lui dit ce qu'il constate et
//!   exécute son plan (`driver`) ;
//! - le SYSTÈME (enveloppe ed25519, préparation, échange atomique, assistant
//!   `tentacle-update`, période d'essai) est dans `tentacle-updater`, qui se construit seul ;
//! - ici : le flux compilé et le réseau (`feed`), le canal de cette installation
//!   (`channel`), la pose et la période d'essai (`install`), le pilote (`driver`).
//!
//! Sans flux ni clé publique compilés, le moteur est ÉTEINT : aucun accès réseau. Modèle :
//! `apps/desktop-cef/src/update/`, `docs/MISE-A-JOUR.md`.

mod bench_files;
pub mod channel;
pub mod driver;
pub mod feed;
pub mod install;
mod start;
mod trial;

pub use install::on_quit;
pub use start::{drive, resume_route};

/// Ouvre une adresse web dans le navigateur du système (la page d'une version, sur demande) — jamais
/// autre chose qu'une adresse `https://` ou `http://`.
pub fn open_external(url: &str) -> std::io::Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(std::io::Error::other("adresse refusée"));
    }
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "start", ""]);
        command
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    command.arg(url).spawn().map(drop)
}
