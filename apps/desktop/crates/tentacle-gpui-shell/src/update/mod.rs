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

/// Ce que l'app accepte d'ouvrir : une page web, ou la fiche d'une BOUTIQUE (`macappstore://`
/// vers l'App Store, `ms-windows-store://` vers le Microsoft Store — sans elles, « Mettre à
/// jour » d'une installation de boutique ne faisait rien, I-17). Rien d'autre.
pub fn openable(url: &str) -> bool {
    [
        "https://",
        "http://",
        "macappstore://apps.apple.com/",
        "ms-windows-store://pdp/",
    ]
    .iter()
    .any(|prefix| url.starts_with(prefix))
        && !url.chars().any(|c| c.is_whitespace() || c == '"')
}

/// Ouvre une adresse (page d'une version, fiche de la boutique) par le système.
pub fn open_external(url: &str) -> std::io::Result<()> {
    if !openable(url) {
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

#[cfg(test)]
mod tests {
    #[test]
    fn web_pages_and_the_two_store_pages_open_nothing_else() {
        for url in [
            "https://github.com/Knaox/Tentacle-TV/releases",
            "macappstore://apps.apple.com/app/id6760205634?mt=12",
            "ms-windows-store://pdp/?ProductId=9NKHL0T84245",
        ] {
            assert!(super::openable(url), "{url}");
        }
        for url in [
            "file:///etc/passwd",
            "macappstore://evil.test/x",
            "ms-windows-store://review",
            "javascript:x",
            "https://a b",
        ] {
            assert!(!super::openable(url), "{url}");
        }
    }
}
