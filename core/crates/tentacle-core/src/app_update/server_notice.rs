//! « SERVEUR TENTACLE À METTRE À JOUR » — la règle, pure, portage à l'identique de
//! `packages/shared/src/notices/serverUpdateNotice.ts` (et de la part de `noticePolicy.ts` /
//! `noticeContent.ts` qui la concerne). Deux degrés, jamais ensemble :
//!
//! - **Obligatoire** (`serverUpdate`) : le serveur est plus ancien que l'exigence de CE client
//!   (`minServer`). BLOQUANT : il ne s'efface pas seul et ne se masque jamais pour de bon.
//! - **Invitation** (`serverNews`) : le serveur atteint l'exigence mais ne déclare pas une
//!   capacité que ce client connaît — seulement vers une version PUBLIÉE ; « Ne plus afficher
//!   jusqu'aux prochaines nouveautés » retient la version de la nouveauté manquante la plus récente
//!   (rappel du compte `serverUpdate`).
//!
//! Seul un administrateur peut y remédier : lui seul est averti.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::capabilities::{SERVER_CAPABILITIES, missing_server_capabilities};

/// « 1.22.3 » → [1, 22, 3] ; un segment illisible vaut 0 (« dev » → [0]).
fn version_parts(version: &str) -> [u64; 3] {
    let trimmed = version.trim();
    let trimmed = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let mut parts = [0; 3];
    for (slot, part) in parts.iter_mut().zip(trimmed.split(['.', '+', '-'])) {
        // `Number.parseInt` : les chiffres de tête seulement.
        let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
        *slot = digits.parse().unwrap_or(0);
    }
    parts
}

/// L'ordre de deux versions (« 1.2 » vaut « 1.2.0 »).
pub fn compare_app_versions(a: &str, b: &str) -> std::cmp::Ordering {
    version_parts(a).cmp(&version_parts(b))
}

/// Le serveur manque-t-il l'exigence du client ? Version inconnue : on ne devine pas.
pub fn is_server_outdated(server_version: Option<&str>, min_server: &str) -> bool {
    server_version.is_some_and(|version| !version.is_empty() && compare_app_versions(version, min_server).is_lt())
}

/// Le masquage tient-il encore ? Oui tant que la version retenue (`mark`) couvre celle d'aujourd'hui.
pub fn is_server_update_masked(mark: Option<&str>, version: &str) -> bool {
    mark.is_some_and(|mark| !mark.is_empty() && compare_app_versions(mark, version).is_ge())
}

/// La version de la nouveauté manquante la plus récente QUI EXISTE (`since` ≤ `ceiling`).
pub fn newest_published_missing_since(capabilities: &[&str], ceiling: &str) -> Option<&'static str> {
    let missing = missing_server_capabilities(capabilities);
    let mut newest: Option<&'static str> = None;
    for (key, since) in SERVER_CAPABILITIES {
        if !missing.contains(key) || compare_app_versions(since, ceiling).is_gt() {
            continue;
        }
        if newest.is_none_or(|current| compare_app_versions(since, current).is_gt()) {
            newest = Some(since);
        }
    }
    newest
}

/// Ce que la règle lit. Un `None` EXTÉRIEUR : « pas encore lu » (l'`undefined` de la référence).
#[derive(Clone, Debug, Default)]
pub struct ServerNoticeInput<'a> {
    pub server_version: Option<&'a str>,
    pub min_server: &'a str,
    pub is_admin: bool,
    pub capabilities: Option<&'a [&'a str]>,
    /// Le masquage du compte : `Some(None)` aucun, `Some(Some(marque))`.
    pub dismissal: Option<Option<&'a str>>,
    /// La dernière version PUBLIÉE : `Some(None)` inconnue (le plafond est alors le serveur lui-même).
    pub latest_published: Option<Option<&'a str>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum ServerNoticeKind {
    ServerUpdate,
    ServerNews,
}

/// L'avis à montrer, et ses mots (espace `notices`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub struct ServerNotice {
    pub kind: ServerNoticeKind,
    /// Bloquant : il reste jusqu'à ce qu'on le ferme, jamais masquable.
    pub blocking: bool,
    pub title_key: String,
    pub text_key: String,
    /// La version exigée et celle du serveur (`{{required}}`, `{{server}}`).
    pub required: String,
    pub server: String,
    pub action_key: String,
    /// La page du tableau de bord qui dit comment.
    pub action_path: String,
    /// « Ne plus afficher… » et ce qu'on dit une fois masqué ; `None` : jamais masquable.
    pub dismiss_key: Option<String>,
    pub dismissed_key: Option<String>,
    /// La marque à retenir si l'administrateur masque (rappel `serverUpdate`).
    pub mark: Option<String>,
}

/// Le rappel du compte qui masque l'invitation.
pub const SERVER_NEWS_HINT: &str = "serverUpdate";

/// L'avis du moment — l'obligatoire d'abord (`NOTICE_RULES`), sinon l'invitation ; `None` : rien.
pub fn server_notice(input: &ServerNoticeInput<'_>) -> Option<ServerNotice> {
    let server = input.server_version.unwrap_or_default();
    let outdated = is_server_outdated(input.server_version, input.min_server);
    let base = |kind, blocking| ServerNotice {
        kind,
        blocking,
        title_key: String::new(),
        text_key: String::new(),
        required: input.min_server.to_owned(),
        server: server.to_owned(),
        action_key: "notices:serverUpdateHow".to_owned(),
        action_path: "/admin".to_owned(),
        dismiss_key: None,
        dismissed_key: None,
        mark: None,
    };
    if !input.is_admin {
        return None;
    }
    if outdated {
        return Some(ServerNotice {
            title_key: "notices:serverUpdateTitle".to_owned(),
            text_key: "notices:serverUpdateText".to_owned(),
            ..base(ServerNoticeKind::ServerUpdate, true)
        });
    }
    // L'invitation : rien tant que la version, les capacités, la dernière publiée et le masquage
    // ne sont pas lus (une invitation qui paraît puis disparaît serait pire que rien).
    let (Some(capabilities), Some(dismissal), Some(latest)) =
        (input.capabilities, input.dismissal, input.latest_published)
    else {
        return None;
    };
    if server.is_empty() {
        return None;
    }
    let ceiling = latest.unwrap_or(server);
    let mark = newest_published_missing_since(capabilities, ceiling)?;
    if is_server_update_masked(dismissal, mark) {
        return None;
    }
    Some(ServerNotice {
        title_key: "notices:serverNewsTitle".to_owned(),
        text_key: "notices:serverNewsText".to_owned(),
        dismiss_key: Some("notices:serverNewsDismiss".to_owned()),
        dismissed_key: Some("notices:serverNewsDismissed".to_owned()),
        mark: Some(mark.to_owned()),
        ..base(ServerNoticeKind::ServerNews, false)
    })
}
