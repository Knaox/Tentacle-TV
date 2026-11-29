//! Le réseau, MESURÉ, porte-t-il le flux ? — la seule base d'un « la connexion
//! est trop lente » (décision du 2026-10-01 : un serveur qui transcode
//! lentement n'est pas une connexion lente, et le dire envoyait l'utilisateur
//! chercher la panne au mauvais endroit).
//!
//! Portage à l'identique de `networkShortfall.ts` (tv-core). `measured_bps` :
//! le témoin de débit (BitrateTest de l'api-client, la voie du média) ;
//! `needed_bps` : ce que le flux demande — le palier d'un transcodage, ou le
//! débit du fichier lu tel quel. L'écart quand la mesure est SOUS le besoin,
//! sinon `None` : mesure absente ou besoin inconnu compris — on n'accuse
//! jamais le réseau sans l'avoir mesuré.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NetworkShortfall {
    pub measured_bps: f64,
    pub needed_bps: f64,
}

pub fn network_shortfall(measured_bps: Option<f64>, needed_bps: Option<f64>) -> Option<NetworkShortfall> {
    let (measured_bps, needed_bps) = (measured_bps?, needed_bps?);
    if measured_bps <= 0.0 || needed_bps <= 0.0 {
        return None;
    }
    (measured_bps < needed_bps).then_some(NetworkShortfall {
        measured_bps,
        needed_bps,
    })
}
