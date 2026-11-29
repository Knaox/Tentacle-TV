//! « Wi-Fi seulement » : quel réseau croire, et quand relever les transferts
//! mis de côté. Règles PURES (recette Android du 21/10, D3 : un titre restait
//! « En attente » à 0 % en plein Wi-Fi).
//!
//! Portage à l'identique de `connectivity/wifiOnlyRule.ts`. Deux défauts y
//! menaient :
//! - sur Android, expo-network relit le type AVANT que le Wi-Fi devienne le
//!   réseau par défaut, et plus jamais ensuite : il restait « cellulaire ». Le
//!   réseau par défaut suivi par le module natif l'emporte donc, quand il sait ;
//! - la reprise exigeait un serveur DÉJÀ sondé joignable : le Wi-Fi reconnu
//!   avant la première sonde laissait la ligne de côté. Un serveur injoignable
//!   n'a pas besoin de cette garde — le moteur remet de côté ce qu'il ne peut
//!   pas lancer.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::network_link::OfflineNetworkType;

/// Le réseau par défaut suivi par le natif (Android), sinon celui
/// d'expo-network. « Inconnu » ne l'emporte jamais.
pub fn prefer_default_network(
    default_network: Option<OfflineNetworkType>,
    reported: OfflineNetworkType,
) -> OfflineNetworkType {
    match default_network {
        None | Some(OfflineNetworkType::Unknown) => reported,
        Some(default_network) => default_network,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineWifiOnlyContext {
    pub wifi_only: bool,
    pub network_type: OfflineNetworkType,
    /// « Continuer en données mobiles » accepté pour cette session.
    pub cellular_ack: bool,
    /// Le serveur, selon la dernière sonde : `null` tant qu'aucune n'a répondu.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub reachable: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineWifiOnlyAction {
    Suspend,
    Resume,
    None,
}

/// Ce que le réseau du moment impose aux transferts : tout mettre de côté
/// (données mobiles sous « Wi-Fi seulement »), relever ce qui attendait, ou
/// rien (serveur su injoignable : le retour du serveur relèvera).
pub fn wifi_only_action(ctx: &OfflineWifiOnlyContext) -> OfflineWifiOnlyAction {
    if ctx.wifi_only && ctx.network_type == OfflineNetworkType::Cellular && !ctx.cellular_ack {
        return OfflineWifiOnlyAction::Suspend;
    }
    if ctx.reachable == Some(false) {
        OfflineWifiOnlyAction::None
    } else {
        OfflineWifiOnlyAction::Resume
    }
}
