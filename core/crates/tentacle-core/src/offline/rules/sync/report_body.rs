//! Ce qui part vers Jellyfin pour resynchroniser une progression regardée
//! hors ligne.
//!
//! Portage à l'identique de `sync/reportBody.ts` (offline-core) :
//! - `report_body` : le corps historique (bureau) — `POST UserItems/{id}/UserData`
//!   avec `Played`, position et date réelle du visionnage ;
//! - `report_request` (mobile) : un titre VU passe par « marquer comme lu »
//!   (`Users/{u}/PlayedItems/{id}?datePlayed=`, qui incrémente le compteur de
//!   lectures et pose la date) ; un arrêt partiel n'envoie que la position et
//!   la date, JAMAIS `Played: false` — Jellyfin lui-même ne dé-marque pas un
//!   titre sur un arrêt ;
//! - `drain_outcome` et `server_is_newer` : la politique du drain.
//!
//! Une date hors de ce que JavaScript sait écrire (au-delà de l'an 275 760)
//! ferait lever `toISOString` : ici, elle est simplement omise.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_date::js_date_to_iso_string;
use crate::playback::quality::js_encode_uri_component;

/// Un rapport en attente, réduit à ce que ces règles lisent (`PendingReport`).
/// La ligne entière de la base est `engine::local_playback::OfflinePendingReport`,
/// qui s'y convertit : un seul type porte ce nom sur la porte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineReportFacts {
    pub item_id: String,
    pub position_ticks: f64,
    pub played: bool,
    /// « Non vu » EXPLICITE (le geste « Marquer comme non vu » hors ligne) : le serveur dé-marque.
    #[serde(default)]
    pub unplayed: bool,
    /// L'instant réel du visionnage (epoch ms).
    pub occurred_at_utc: f64,
}

/// Ce que le serveur sait du titre, réduit au seul champ lu ici (`ServerUserData`).
/// L'entrée entière est `engine::reconcile::OfflineServerUserData`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineServerLastPlayed {
    /// `LastPlayedDate` en millisecondes ; `null` = jamais vu (ou dé-marqué).
    pub last_played_at_ms: Option<f64>,
}

impl From<&crate::offline::engine::local_playback::OfflinePendingReport> for OfflineReportFacts {
    fn from(report: &crate::offline::engine::local_playback::OfflinePendingReport) -> Self {
        Self {
            item_id: report.item_id.clone(),
            position_ticks: report.position_ticks as f64,
            played: report.played,
            unplayed: report.unplayed,
            occurred_at_utc: report.occurred_at_utc as f64,
        }
    }
}

impl From<&crate::offline::engine::reconcile::OfflineServerUserData> for OfflineServerLastPlayed {
    fn from(server: &crate::offline::engine::reconcile::OfflineServerUserData) -> Self {
        Self {
            last_played_at_ms: server.last_played_at_ms,
        }
    }
}

/// Le corps d'un rapport (champs de Jellyfin, dans cet ordre).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct OfflineReportBody {
    pub playback_position_ticks: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub played: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_played_date: Option<String>,
}

/// La date du visionnage, s'il en a une.
fn occurred_at(report: &OfflineReportFacts) -> Option<String> {
    (report.occurred_at_utc > 0.0)
        .then(|| js_date_to_iso_string(report.occurred_at_utc))
        .flatten()
}

pub fn report_body(report: &OfflineReportFacts) -> OfflineReportBody {
    OfflineReportBody {
        playback_position_ticks: if report.played { 0.0 } else { report.position_ticks },
        played: Some(report.played),
        last_played_date: occurred_at(report).filter(|_| report.played),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineReportRequest {
    /// `POST` ; `DELETE` pour un « non vu » explicite (`unplayed`).
    pub method: String,
    /// Relatif à `/api/jellyfin/`.
    pub path: String,
    pub body: Option<OfflineReportBody>,
}

/// La requête d'un rapport — les deux routes que le proxy laisse passer
/// (`Users/{u}/PlayedItems/{id}`, `UserItems/{id}/UserData`).
///
/// Un « non vu » EXPLICITE (`unplayed`) rejoue le geste d'en ligne : `DELETE PlayedItems` (Jellyfin
/// remet aussi la date et le compteur à zéro) ; repris ensuite pour une partie, il devient la
/// position AVEC `Played: false` — le seul cas où ce champ part faux.
pub fn report_request(report: &OfflineReportFacts, user_id: &str) -> OfflineReportRequest {
    let date = occurred_at(report);
    let method = "POST".to_owned();
    if report.unplayed && !report.played {
        if report.position_ticks <= 0.0 {
            let user = js_encode_uri_component(user_id);
            return OfflineReportRequest {
                method: "DELETE".to_owned(),
                path: format!("Users/{user}/PlayedItems/{}", report.item_id),
                body: None,
            };
        }
        return OfflineReportRequest {
            method,
            path: format!("UserItems/{}/UserData", report.item_id),
            body: Some(OfflineReportBody {
                playback_position_ticks: report.position_ticks,
                played: Some(false),
                last_played_date: date,
            }),
        };
    }
    if report.played {
        let query = date.map_or_else(String::new, |date| {
            format!("?datePlayed={}", js_encode_uri_component(&date))
        });
        let user = js_encode_uri_component(user_id);
        return OfflineReportRequest {
            method,
            path: format!("Users/{user}/PlayedItems/{}{query}", report.item_id),
            body: None,
        };
    }
    OfflineReportRequest {
        method,
        path: format!("UserItems/{}/UserData", report.item_id),
        body: Some(OfflineReportBody {
            playback_position_ticks: report.position_ticks,
            played: None,
            last_played_date: date,
        }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineDrainOutcome {
    Synced,
    Skipped,
    Stop,
}

/// 2xx → synchronisé ; 400 / 404 / 410 / 422 → le titre est perdu pour le
/// serveur, on passe (marqué synchronisé) ; 401 / 403 / 408 / 429 / 5xx /
/// réseau (`None`) → on s'arrête, le reste attend le prochain passage.
pub fn drain_outcome(status: Option<f64>) -> OfflineDrainOutcome {
    match status {
        Some(status) if (200.0..300.0).contains(&status) => OfflineDrainOutcome::Synced,
        Some(status) if [400.0, 404.0, 410.0, 422.0].contains(&status) => OfflineDrainOutcome::Skipped,
        _ => OfflineDrainOutcome::Stop,
    }
}

/// Dernier écrivain gagne : le serveur a vu ce titre APRÈS ce rapport ?
pub fn server_is_newer(report: &OfflineReportFacts, server: Option<&OfflineServerLastPlayed>) -> bool {
    server
        .and_then(|server| server.last_played_at_ms)
        .is_some_and(|last_played_at_ms| last_played_at_ms > report.occurred_at_utc)
}
