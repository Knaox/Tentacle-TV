//! La commande qui met le serveur à jour, à copier en un geste — portage de
//! `packages/shared/src/serverUpdate/updateCommands.ts`. La plus juste
//! possible avec ce que le serveur sait de lui-même SANS parler à Docker.
//! Hors conteneur, ou l'app Windows (le Microsoft Store) : aucune commande.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::text::js_trim;

/// L'image officielle du serveur.
pub const SERVER_IMAGE_REPOSITORY: &str = "ghcr.io/knaox/tentacle-tv";

/// Comment le serveur tourne, tel qu'il le sait de lui-même (`ServerInstall`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ServerInstall {
    /// `docker`, `podman`, `none`.
    pub runtime: String,
    pub repository: String,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub channel: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdatePin {
    pub from: String,
    pub to: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ServerUpdateCommands {
    /// À lancer dans le dossier du fichier compose.
    pub compose: String,
    /// Tire l'image visée, avant de recréer le conteneur.
    pub run: String,
    pub image: String,
    /// L'installation fige une version : `compose pull` n'irait rien chercher de neuf.
    pub pinned: Option<UpdatePin>,
    /// L'étiquette n'est pas déclarée : la commande suppose `:latest`.
    pub assumed_tag: bool,
}

/// « v1.22.3 », « 1.22.3 », « v1.22.2-webos-1.0.1 » : une version figée (préfixe).
fn is_version_tag(tag: &str) -> bool {
    let body = tag.strip_prefix('v').unwrap_or(tag);
    let mut parts = body.splitn(3, '.');
    let number = |part: Option<&str>| part.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let (a, b, c) = (parts.next(), parts.next(), parts.next());
    // Le troisième nombre n'a besoin que d'un chiffre en tête (`\d+` sans `$`).
    number(a) && number(b) && c.is_some_and(|c| c.bytes().next().is_some_and(|b| b.is_ascii_digit()))
}

pub fn build_update_commands(install: &ServerInstall, latest: Option<&str>) -> Option<ServerUpdateCommands> {
    if install.runtime == "none" || install.channel.as_deref() == Some("microsoft-store") {
        return None;
    }
    let cli = if install.runtime == "podman" {
        "podman"
    } else {
        "docker"
    };
    let repository = Some(js_trim(&install.repository))
        .filter(|r| !r.is_empty())
        .unwrap_or(SERVER_IMAGE_REPOSITORY);
    let declared = install.tag.as_deref().map(js_trim).filter(|tag| !tag.is_empty());
    let pinned_from = declared.filter(|tag| is_version_tag(tag));
    let target = match pinned_from {
        Some(from) => latest.filter(|latest| !latest.is_empty()).map(|latest| {
            if from.starts_with('v') {
                format!("v{latest}")
            } else {
                latest.to_owned()
            }
        }),
        None => Some(declared.unwrap_or("latest").to_owned()),
    };
    let shown = target
        .clone()
        .or_else(|| pinned_from.map(str::to_owned))
        .unwrap_or_default();
    let image = format!("{repository}:{shown}");
    Some(ServerUpdateCommands {
        compose: format!("{cli} compose pull && {cli} compose up -d"),
        run: format!("{cli} pull {image}"),
        image,
        pinned: pinned_from.map(|from| UpdatePin {
            from: from.to_owned(),
            to: target,
        }),
        assumed_tag: declared.is_none(),
    })
}
