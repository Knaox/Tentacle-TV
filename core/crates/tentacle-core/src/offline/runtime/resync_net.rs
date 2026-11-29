//! Le RÉSEAU de la resynchronisation : la lecture groupée de l'état serveur
//! et l'envoi d'un rapport, par le client Jellyfin de la session — en direct
//! comme par le proxy du serveur Tentacle, les mêmes chemins.
//!
//! Ni l'un ni l'autre ne compte vers la fin de session : un 401 arrête le
//! tour, il ne déconnecte personne (l'envoi d'avant était un `fetch` nu).

use serde::{Deserialize, Serialize};

use crate::host::HttpMethod;
use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::offline::engine::reconcile::{OfflineServerUserData, parse_user_data_items};
use crate::offline::rules::js_json::js_json_parse;
use crate::offline::rules::sync::{
    OfflineDrainOutcome, OfflineReportBody, OfflineReportFacts, drain_outcome, report_request,
};
use crate::text::encode_uri_component;

/// Titres par lecture groupée.
const CHUNK: usize = 50;

/// L'état serveur des titres, un par titre (le dernier lu l'emporte) ; `None`
/// dès qu'un paquet échoue — réseau, refus, réponse illisible.
pub(super) async fn fetch_user_data(
    jellyfin: &JellyfinClient,
    user_id: &str,
    ids: &[String],
) -> Option<Vec<OfflineServerUserData>> {
    let path = format!("/Users/{}/Items", encode_uri_component(user_id));
    let mut out: Vec<OfflineServerUserData> = Vec::new();
    for chunk in ids.chunks(CHUNK) {
        let request = JellyfinRequest::get(path.clone())
            .query("ids", chunk.join(","))
            .query("enableUserData", "true")
            .telemetry();
        let response = jellyfin.send(request).await.ok()?;
        let raw = js_json_parse(&String::from_utf8_lossy(&response.body))?;
        for entry in parse_user_data_items(&raw) {
            match out.iter_mut().find(|known| known.item_id == entry.item_id) {
                Some(known) => *known = entry,
                None => out.push(entry),
            }
        }
    }
    Some(out)
}

/// Le corps tel qu'il part : Jellyfin refuse « 12000000.0 » pour un entier,
/// les ticks s'écrivent donc sans fraction.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WireBody<'a> {
    playback_position_ticks: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    played: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_played_date: Option<&'a str>,
}

impl<'a> From<&'a OfflineReportBody> for WireBody<'a> {
    // Les ticks viennent d'une colonne entière de la base : rien n'est perdu.
    #[allow(clippy::cast_possible_truncation)]
    fn from(body: &'a OfflineReportBody) -> Self {
        Self {
            playback_position_ticks: body.playback_position_ticks as i64,
            played: body.played,
            last_played_date: body.last_played_date.as_deref(),
        }
    }
}

/// Envoie UN rapport, et dit ce que le drain en fait : pris, passé (le titre
/// est perdu pour le serveur), ou arrêt (panne : le reste attend).
pub(super) async fn push(jellyfin: &JellyfinClient, user_id: &str, report: &OfflineReportFacts) -> OfflineDrainOutcome {
    let wanted = report_request(report, user_id);
    // `path` est relatif à la racine de Jellyfin, paramètres déjà encodés compris.
    let mut request = JellyfinRequest::new(HttpMethod::Post, format!("/{}", wanted.path)).telemetry();
    if let Some(body) = &wanted.body {
        request = request.json(&WireBody::from(body));
    }
    match jellyfin.send(request).await {
        Ok(response) => drain_outcome(Some(f64::from(response.status))),
        Err(error) => drain_outcome(error.status().map(f64::from)),
    }
}
