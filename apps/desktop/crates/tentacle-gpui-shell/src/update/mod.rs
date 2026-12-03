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

/// Le NUMÉRO DE BUILD de ce paquet, COMPILÉ (`TENTACLE_PACKAGE_BUILD` : la CI y met les minutes
/// depuis le 2024-01-01, le même nombre que le CFBundleVersion de macOS) ; 0 : inconnu (un
/// binaire de développement). Il ne compte que sur le canal `dev` du flux, où un paquet ne
/// change pas de version (`tentacle-core` `app_update/release.rs`).
pub fn build_number() -> u64 {
    parse_build(option_env!("TENTACLE_PACKAGE_BUILD"))
}

/// Des chiffres seulement, sans zéro en tête ; tout le reste se lit « inconnu ».
fn parse_build(text: Option<&str>) -> u64 {
    text.filter(|text| !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

/// Ce que `--build-info` dit en plus de ce que portent les comptes (`base`, un objet JSON) : le
/// build compilé et le canal du flux (`null` : moteur de mise à jour éteint) — les paquets le
/// recopient (`build-info.json`), la CI le relit avant de publier un flux.
pub fn build_info_json(base: &str) -> String {
    let mut info: serde_json::Value = serde_json::from_str(base).unwrap_or_default();
    if let Some(object) = info.as_object_mut() {
        let channel = feed::configured().filter(|feed| !feed.listing).map(|feed| feed.channel);
        object.insert("build".to_owned(), build_number().into());
        object.insert("updateChannel".to_owned(), channel.into());
    }
    info.to_string()
}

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
    fn the_compiled_build_is_digits_only_and_anything_else_is_unknown() {
        assert_eq!(super::parse_build(Some("1538123")), 1_538_123);
        for odd in [
            None,
            Some(""),
            Some("0"),
            Some("012"),
            Some("12a"),
            Some("-3"),
            Some("1.5"),
            Some(" 7"),
        ] {
            assert_eq!(super::parse_build(odd), 0, "{odd:?}");
        }
    }

    #[test]
    fn the_build_info_keeps_what_the_accounts_said_and_adds_the_build() {
        let said: serde_json::Value =
            serde_json::from_str(&super::build_info_json(r#"{"schema":1,"jellyfinDirect":false}"#)).expect("du JSON");
        assert_eq!((&said["schema"], &said["jellyfinDirect"]), (&1.into(), &false.into()));
        assert!(said["build"].is_u64() && said.get("updateChannel").is_some());
    }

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
