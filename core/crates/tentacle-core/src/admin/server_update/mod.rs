//! La carte « Serveur Tentacle » du tableau de bord — portage de
//! `packages/shared/src/serverUpdate/{serverUpdateStatus,serverUpdateContract,
//! updateCommands}.ts` (parité : `core/parity/admin/serverUpdate*.cases.json`).
//!
//! La carte est un ÉTAT, toujours visible : la version en service, la
//! dernière publiée, « conseillée » ou « obligatoire ». Le serveur ne parle
//! jamais à Docker : la carte donne la commande à copier (`commands`).

pub mod commands;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::text::js_trim;

/// Ce que la carte dit de la version en service.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum ServerUpdateStatus {
    UpToDate,
    Advised,
    Mandatory,
    Ahead,
    Unknown,
    /// Le Microsoft Store met le serveur à jour (l'app Windows).
    Automatic,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ServerUpdateVerdict {
    pub status: ServerUpdateStatus,
    /// La plus haute exigence connue AU-DESSUS de la version en service.
    pub required: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ServerUpdateInput {
    pub current: String,
    /// La dernière version publiée ; `null` : inconnue.
    #[serde(default)]
    pub latest: Option<String>,
    /// `minServer` publié avec les clients : ne compte qu'une fois sa version PUBLIÉE.
    #[serde(default)]
    pub required_by_clients: Option<String>,
    /// `minServer` de CE client : compte toujours.
    #[serde(default)]
    pub client_minimum: Option<String>,
    /// `microsoft-store` ; absent : image, ou installation à la main.
    #[serde(default)]
    #[ts(optional)]
    pub channel: Option<String>,
}

fn digits(part: &str) -> Option<u32> {
    (!part.is_empty() && part.len() <= 4 && part.bytes().all(|b| b.is_ascii_digit()))
        .then(|| part.parse().ok())
        .flatten()
}

/// `+build` : une lettre ou un chiffre, puis jusqu'à 63 de `[0-9A-Za-z.-]`.
fn build_metadata(meta: &str) -> bool {
    let mut bytes = meta.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_alphanumeric())
        && meta.len() <= 64
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

/// « 1.22.3 » ou « v1.22.3 » → `[1, 22, 3]` ; `None` pour tout le reste
/// (pré-versions comprises). Une métadonnée de build (« +preview.abc ») ne compte pas.
pub fn parse_server_version(raw: &str) -> Option<[u32; 3]> {
    let trimmed = js_trim(raw);
    let body = trimmed.strip_prefix('v').unwrap_or(trimmed);
    let (core, meta) = match body.split_once('+') {
        Some((core, meta)) => (core, Some(meta)),
        None => (body, None),
    };
    if meta.is_some_and(|meta| !build_metadata(meta)) {
        return None;
    }
    let mut parts = core.split('.');
    let version = [digits(parts.next()?)?, digits(parts.next()?)?, digits(parts.next()?)?];
    parts.next().is_none().then_some(version)
}

fn parse_opt(raw: Option<&str>) -> Option<[u32; 3]> {
    raw.and_then(parse_server_version)
}

/// Négatif si `a` est plus ancienne que `b` ; une version illisible se range avant toutes.
pub fn compare_server_versions(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (parse_server_version(a), parse_server_version(b)) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => Ordering::Greater,
        (None, Some(_)) => Ordering::Less,
        (None, None) => Ordering::Equal,
    }
}

pub fn resolve_server_update(input: &ServerUpdateInput) -> ServerUpdateVerdict {
    use std::cmp::Ordering;
    let latest = input
        .latest
        .as_deref()
        .filter(|latest| parse_server_version(latest).is_some());
    let published = input.required_by_clients.as_deref().filter(|required| {
        latest.is_some_and(|latest| {
            parse_server_version(required).is_some() && compare_server_versions(required, latest) != Ordering::Greater
        })
    });
    let own = input
        .client_minimum
        .as_deref()
        .filter(|own| parse_opt(Some(own)).is_some());
    let required = [published, own]
        .into_iter()
        .flatten()
        .filter(|version| compare_server_versions(version, &input.current) == Ordering::Greater)
        .fold(None::<&str>, |highest, version| match highest {
            Some(highest) if compare_server_versions(version, highest) != Ordering::Greater => Some(highest),
            _ => Some(version),
        });
    let verdict = |status| ServerUpdateVerdict { status, required: None };
    if let Some(required) = required {
        return ServerUpdateVerdict {
            status: ServerUpdateStatus::Mandatory,
            required: Some(required.to_owned()),
        };
    }
    if input.channel.as_deref() == Some("microsoft-store") {
        return verdict(ServerUpdateStatus::Automatic);
    }
    let Some(latest) = latest else {
        return verdict(ServerUpdateStatus::Unknown);
    };
    verdict(match compare_server_versions(&input.current, latest) {
        Ordering::Less => ServerUpdateStatus::Advised,
        Ordering::Equal => ServerUpdateStatus::UpToDate,
        Ordering::Greater => ServerUpdateStatus::Ahead,
    })
}
