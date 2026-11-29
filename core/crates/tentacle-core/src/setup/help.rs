//! « Besoin d'aide ? » au pied de chaque écran de l'assistant, et les pages
//! du site — portage de `setupHelp.ts` et `setupDocLinks.ts` (parité :
//! `core/parity/setup/help.cases.json`). Les questions sont des clés i18n
//! (`help_<étape>_<id>_q|a`, espace `setupWizard`) ; les adresses du site
//! sont STABLES : on n'en renomme aucune.

use super::flow::SetupStep;

pub const SETUP_DOCS_BASE: &str = "https://tentacletv.app/docs/server/";

/// Les questions d'un écran, dans l'ordre.
pub fn setup_help(step: SetupStep) -> &'static [&'static str] {
    match step {
        SetupStep::Welcome => &["what", "time"],
        SetupStep::Code => &["where", "why"],
        SetupStep::Jellyfin => &["kinds", "missing"],
        SetupStep::Account => &["which", "stored"],
        SetupStep::SignIn => &["which", "forgot"],
        SetupStep::Libraries => &["what", "missing", "windows"],
        SetupStep::Recommended => &["all", "restart"],
        SetupStep::Tmdb => &["what", "free", "later"],
        SetupStep::Recap => &["what", "clientUrl"],
        SetupStep::Apply => &["what", "failed"],
        SetupStep::Remote => &["needed", "proxy", "nothing"],
        SetupStep::Done => &["missing", "reopen"],
    }
}

/// Le nom d'un écran tel que l'écrivent les clés (`help_signIn_…`).
pub fn step_key(step: SetupStep) -> &'static str {
    match step {
        SetupStep::Welcome => "welcome",
        SetupStep::Code => "code",
        SetupStep::Jellyfin => "jellyfin",
        SetupStep::Account => "account",
        SetupStep::Libraries => "libraries",
        SetupStep::SignIn => "signIn",
        SetupStep::Recommended => "recommended",
        SetupStep::Tmdb => "tmdb",
        SetupStep::Recap => "recap",
        SetupStep::Apply => "apply",
        SetupStep::Remote => "remote",
        SetupStep::Done => "done",
    }
}

/// Le chemin d'un sujet sous la base, ancre comprise ; `None` : sujet inconnu.
pub fn doc_path(topic: &str) -> Option<&'static str> {
    Some(match topic {
        "home" => "",
        "beforeYouStart" => "before-you-start/",
        "install" => "install/",
        "windows" => "windows/",
        "welcome" | "code" => "setup-code/",
        "jellyfin" => "choose-jellyfin/",
        "account" => "account/",
        "signIn" => "account/#sign-in",
        "libraries" => "libraries/",
        "librariesExistingEmpty" => "libraries/#existing-jellyfin-without-libraries",
        "librariesFolders" => "libraries/#choose-folders",
        "librariesDockerFolder" => "libraries/#docker-media-folder",
        "recommended" => "recommended-settings/",
        "segmentDetection" => "segment-detection/",
        "recap" | "apply" => "review-and-install/",
        "remote" => "remote-access/",
        "remotePrivatePublic" => "remote-access/#private-or-public",
        "remoteProxy" => "remote-access/#reverse-proxy",
        "remotePorts" => "remote-access/#ports",
        "remoteDirectPlay" => "remote-access/#direct-play",
        "done" => "finish/",
        "addContent" => "add-content/",
        "disableWebUi" => "install/#disable-web-ui",
        "troubleshooting" => "troubleshooting/",
        "faq" => "faq/",
        "gpu" => "gpu/",
        "sqliteMigration" => "sqlite-migration/",
        _ => return None,
    })
}

/// La page d'aide d'un écran ; `None` : l'écran n'a pas (encore) de page.
pub fn setup_help_topic(step: SetupStep, no_libraries: bool, packaging: Option<&str>) -> Option<&'static str> {
    if step == SetupStep::Tmdb {
        return None;
    }
    if packaging == Some("windows-app") && matches!(step, SetupStep::Welcome | SetupStep::Code) {
        return Some("windows");
    }
    if step == SetupStep::Libraries && no_libraries {
        return Some("librariesExistingEmpty");
    }
    Some(step_key(step))
}

/// L'adresse d'une page, dans la langue de l'interface (`fr`, sinon `en`).
pub fn setup_doc_url(topic: &str, language: &str) -> Option<String> {
    let path = doc_path(topic)?;
    let lang = if language.to_lowercase().starts_with("fr") {
        "fr"
    } else {
        "en"
    };
    let (page, anchor) = match path.split_once('#') {
        Some((page, anchor)) => (page, Some(anchor)),
        None => (path, None),
    };
    Some(match anchor {
        Some(anchor) if !anchor.is_empty() => format!("{SETUP_DOCS_BASE}{page}?lang={lang}#{anchor}"),
        _ => format!("{SETUP_DOCS_BASE}{page}?lang={lang}"),
    })
}
