//! POURQUOI l'application ne joint plus son serveur — en mots justes, la même
//! phrase sur tous les clients. Portage à l'identique de
//! `packages/shared/src/connectivity/connectivityCase.ts`.
//!
//! Trois cas, pas un de plus : `device` (l'APPAREIL n'a pas de réseau),
//! `server` (le serveur Tentacle ne répond pas, ou pas à temps), `jellyfin`
//! (le serveur Tentacle répond, Jellyfin derrière lui non).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ConnectivityCase {
    Device,
    Server,
    Jellyfin,
}

impl ConnectivityCase {
    fn as_str(self) -> &'static str {
        match self {
            Self::Device => "device",
            Self::Server => "server",
            Self::Jellyfin => "jellyfin",
        }
    }
}

/// La cause d'une sonde (« network », « timeout », « backend », « jellyfin »),
/// rendue en cas. `timeout` : on ne peut pas dire mieux que « vérifiez votre
/// connexion ou le serveur » (le cas `server`). Autre chose, ou rien : `None`.
pub fn connectivity_case_of(reason: Option<&str>) -> Option<ConnectivityCase> {
    match reason? {
        "network" => Some(ConnectivityCase::Device),
        "timeout" | "backend" => Some(ConnectivityCase::Server),
        "jellyfin" => Some(ConnectivityCase::Jellyfin),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConnectivityCopy {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub title_key: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub hint_key: crate::wire::FixedStr,
}

pub fn connectivity_copy(kind: ConnectivityCase) -> ConnectivityCopy {
    let (title_key, hint_key) = match kind {
        ConnectivityCase::Device => ("errors:connectivityDeviceTitle", "errors:connectivityDeviceHint"),
        ConnectivityCase::Server => ("errors:connectivityServerTitle", "errors:connectivityServerHint"),
        ConnectivityCase::Jellyfin => ("errors:connectivityJellyfinTitle", "errors:connectivityJellyfinHint"),
    };
    ConnectivityCopy { title_key, hint_key }
}

/// La ligne ajoutée là où un mode hors ligne existe : ce qui reste possible.
pub const CONNECTIVITY_OFFLINE_MODE_KEY: &str = "errors:connectivityOfflineMode";

/// Le temps d'un message de passage hors ligne.
pub const CONNECTIVITY_NOTICE_MS: u32 = 10_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConnectivityNoticeModel {
    pub kind: ConnectivityCase,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub title_key: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub hint_key: crate::wire::FixedStr,
    /// Change à chaque nouvelle occasion : la clé du message et de son compte à rebours.
    pub occasion: String,
    pub duration_ms: u32,
}

/// Le message temporaire d'un passage hors ligne, pur. Il paraît à chaque
/// nouvelle OCCASION — une nouvelle bascule, ou la cause qui change pendant
/// la même — puis s'efface ; rien pour l'occasion déjà dite.
pub fn connectivity_notice_of(
    offline_auto: bool,
    reason: Option<&str>,
    episode: i64,
    done_occasion: Option<&str>,
) -> Option<ConnectivityNoticeModel> {
    if !offline_auto {
        return None;
    }
    let kind = connectivity_case_of(reason)?;
    let occasion = format!("{episode}:{}", kind.as_str());
    if done_occasion == Some(occasion.as_str()) {
        return None;
    }
    let copy = connectivity_copy(kind);
    Some(ConnectivityNoticeModel {
        kind,
        title_key: copy.title_key,
        hint_key: copy.hint_key,
        occasion,
        duration_ms: CONNECTIVITY_NOTICE_MS,
    })
}

/// Le compteur des passages hors ligne : il avance à l'ENTRÉE en hors ligne
/// automatique, jamais pendant.
pub fn next_connectivity_episode(episode: i64, was_offline_auto: bool, is_offline_auto: bool) -> i64 {
    if is_offline_auto && !was_offline_auto {
        episode + 1
    } else {
        episode
    }
}

/// Les mots d'un cas EN CONNEXION DIRECTE : il n'y a pas de serveur Tentacle, Jellyfin EST le
/// serveur. Muet ou en erreur, il se dit « Jellyfin n'est pas joignable », avec l'aide écrite pour
/// lui seul (« vérifiez votre connexion, ou que votre serveur Jellyfin est en ligne ») — jamais celle
/// qui affirme « le serveur Tentacle est connecté ». Avec serveur : les mots de toujours.
pub fn connectivity_copy_here(kind: ConnectivityCase, direct: bool) -> ConnectivityCopy {
    if direct && kind != ConnectivityCase::Device {
        return ConnectivityCopy {
            title_key: "errors:connectivityJellyfinTitle",
            hint_key: "errors:connectivityJellyfinAloneHint",
        };
    }
    connectivity_copy(kind)
}

#[cfg(test)]
mod direct_tests {
    use super::{ConnectivityCase as C, connectivity_copy, connectivity_copy_here};

    #[test]
    fn in_direct_every_outage_names_jellyfin_alone() {
        for kind in [C::Server, C::Jellyfin] {
            let here = connectivity_copy_here(kind, true);
            assert_eq!(here.title_key, "errors:connectivityJellyfinTitle");
            assert_eq!(here.hint_key, "errors:connectivityJellyfinAloneHint");
        }
        for kind in [C::Device, C::Server, C::Jellyfin] {
            assert_eq!(connectivity_copy_here(kind, false), connectivity_copy(kind));
        }
        assert_eq!(connectivity_copy_here(C::Device, true), connectivity_copy(C::Device));
    }
}
