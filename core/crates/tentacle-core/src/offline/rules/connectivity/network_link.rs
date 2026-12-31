//! Le réseau du téléphone, tel qu'expo-network le rapporte, en forme PURE.
//!
//! Portage à l'identique de `connectivity/networkLink.ts`. Ce que valent les
//! champs, mesuré dans les sources natives d'expo-network 8 :
//! - `isConnected` : un réseau est associé ;
//! - `isInternetReachable` : `isConnected` sur iOS, « un réseau actif existe »
//!   sur Android 10+ — jamais « internet est validé ». Il n'apporte un signal
//!   propre que sur Android 9 et avant, et sur le chemin d'exception (`type`
//!   UNKNOWN + `false`), qu'il ne faut PAS prendre pour une bascule. D'où : lu
//!   en `false` STRICT, jamais sur un type inconnu.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct OfflineNetworkLinkState {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub is_connected: Option<bool>,
    pub is_internet_reachable: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineNetworkType {
    Wifi,
    Cellular,
    None,
    Other,
    Unknown,
}

/// Le réseau d'un appareil qu'on emporte, en FAITS : ce que son système en dit, sans rien en conclure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineNetworkFacts {
    /// Un réseau est en place ; `null` : le système n'a encore rien dit.
    pub online: Option<bool>,
    pub wifi: bool,
    pub wired: bool,
    pub cellular: bool,
}

/// Ce que ce réseau est pour nous. Les données mobiles en sont, qu'un forfait les compte ou non : c'est ce que dit le
/// réglage (« Transférer sur données cellulaires »). Android en écartait celles qu'il croit non facturées, l'iPhone non.
pub fn network_of(facts: &OfflineNetworkFacts) -> OfflineNetworkType {
    match facts.online {
        None => OfflineNetworkType::Unknown,
        Some(false) => OfflineNetworkType::None,
        Some(true) if facts.wifi || facts.wired => OfflineNetworkType::Wifi,
        Some(true) if facts.cellular => OfflineNetworkType::Cellular,
        Some(true) => OfflineNetworkType::Other,
    }
}

/// Les faits d'un réseau de ce nom, pour les essais.
#[cfg(test)]
pub(crate) fn facts_named(name: &str) -> OfflineNetworkFacts {
    OfflineNetworkFacts {
        online: (name != "unknown").then_some(name != "none"),
        wifi: name == "wifi",
        wired: false,
        cellular: name == "cellular",
    }
}

/// Un réseau nommé qui n'a pas de données est, pour nous, « aucun ».
fn dataless(state: &OfflineNetworkLinkState) -> bool {
    state.is_connected == Some(false) || state.is_internet_reachable == Some(false)
}

fn upper_type(state: &OfflineNetworkLinkState) -> String {
    state.kind.as_deref().unwrap_or("").to_uppercase()
}

pub fn map_network_type(state: &OfflineNetworkLinkState) -> OfflineNetworkType {
    if state.is_connected == Some(false) {
        return OfflineNetworkType::None;
    }
    let named = |kind| {
        if dataless(state) {
            OfflineNetworkType::None
        } else {
            kind
        }
    };
    match upper_type(state).as_str() {
        "WIFI" => named(OfflineNetworkType::Wifi),
        "CELLULAR" => named(OfflineNetworkType::Cellular),
        "NONE" => OfflineNetworkType::None,
        "UNKNOWN" | "" => OfflineNetworkType::Unknown,
        _ => named(OfflineNetworkType::Other),
    }
}

/// Le téléphone n'a plus de lien utile. « Inconnu » n'est JAMAIS une bascule :
/// l'ignorance n'est pas une panne.
pub fn is_link_lost(state: &OfflineNetworkLinkState) -> bool {
    match upper_type(state).as_str() {
        "" | "UNKNOWN" => false,
        "NONE" => state.is_connected == Some(false),
        _ => dataless(state),
    }
}
