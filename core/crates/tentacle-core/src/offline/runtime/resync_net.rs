//! Le RÉSEAU de la resynchronisation : la lecture groupée de l'état serveur
//! et l'envoi d'un rapport, par le client Jellyfin de la session — en direct
//! comme par le proxy du serveur Tentacle, les mêmes chemins.
//!
//! Ni l'un ni l'autre ne compte vers la fin de session : un 401 arrête le
//! tour, il ne déconnecte personne (l'envoi d'avant était un `fetch` nu).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::host::HttpMethod;
use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::offline::engine::reconcile::{OfflineServerUserData, parse_user_data_items};
use crate::offline::rules::js_json::{JsValue, js_json_parse};
use crate::offline::rules::sync::{
    OfflineDrainOutcome, OfflineReportBody, OfflineReportFacts, drain_outcome, report_request,
};
use crate::text::encode_uri_component;

/// Titres par lecture groupée.
const CHUNK: usize = 50;

/// Ce que la lecture groupée apprend : l'état de chaque titre, et lesquels sont des DOSSIERS
/// (saison, série — un « Saison vue » hors ligne), dont le geste se rejoue autrement.
#[derive(Default)]
pub(super) struct Fetched {
    pub entries: Vec<OfflineServerUserData>,
    pub folders: HashSet<String>,
}

/// Les éléments d'une réponse `Items` (ou d'une liste nue).
fn raw_items(raw: &JsValue) -> &[JsValue] {
    match raw {
        JsValue::Array(items) => items.as_slice(),
        _ => raw.field("Items").and_then(JsValue::as_array).unwrap_or_default(),
    }
}

fn text<'a>(item: &'a JsValue, key: &str) -> Option<&'a str> {
    item.field(key).and_then(JsValue::as_str)
}

/// L'état serveur des titres, un par titre (le dernier lu l'emporte) ; `None`
/// dès qu'un paquet échoue — réseau, refus, réponse illisible.
pub(super) async fn fetch_user_data(jellyfin: &JellyfinClient, user_id: &str, ids: &[String]) -> Option<Fetched> {
    let path = format!("/Users/{}/Items", encode_uri_component(user_id));
    let mut out = Fetched::default();
    for chunk in ids.chunks(CHUNK) {
        let request = JellyfinRequest::get(path.clone())
            .query("ids", chunk.join(","))
            .query("enableUserData", "true")
            .telemetry();
        let response = jellyfin.send(request).await.ok()?;
        let raw = js_json_parse(&String::from_utf8_lossy(&response.body))?;
        for item in raw_items(&raw) {
            if item.field("IsFolder").and_then(JsValue::as_bool) == Some(true)
                && let Some(id) = text(item, "Id")
            {
                out.folders.insert(id.to_owned());
            }
        }
        for entry in parse_user_data_items(&raw) {
            match out.entries.iter_mut().find(|known| known.item_id == entry.item_id) {
                Some(known) => *known = entry,
                None => out.entries.push(entry),
            }
        }
    }
    Some(out)
}

/// L'état serveur des épisodes (titres non-dossiers) d'un dossier, sans les épisodes VIRTUELS
/// (annoncés, absents du disque : Jellyfin les saute aussi quand il marque un dossier) ; `None`
/// sur un échec.
pub(super) async fn fetch_children(
    jellyfin: &JellyfinClient,
    user_id: &str,
    folder_id: &str,
) -> Option<Vec<OfflineServerUserData>> {
    let path = format!("/Users/{}/Items", encode_uri_component(user_id));
    let request = JellyfinRequest::get(path)
        .query("ParentId", folder_id)
        .query("Recursive", "true")
        .query("IsFolder", "false")
        .query("enableUserData", "true")
        .telemetry();
    let response = jellyfin.send(request).await.ok()?;
    let raw = js_json_parse(&String::from_utf8_lossy(&response.body))?;
    let virtual_ids: HashSet<&str> = raw_items(&raw)
        .iter()
        .filter(|item| text(item, "LocationType") == Some("Virtual"))
        .filter_map(|item| text(item, "Id"))
        .collect();
    Some(
        parse_user_data_items(&raw)
            .into_iter()
            .filter(|entry| !virtual_ids.contains(entry.item_id.as_str()))
            .collect(),
    )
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

/// Envoie UN rapport (« vu », position, ou « non vu » : `DELETE`), et dit ce que le drain en fait : pris, passé (le titre
/// est perdu pour le serveur), ou arrêt (panne : le reste attend).
pub(super) async fn push(jellyfin: &JellyfinClient, user_id: &str, report: &OfflineReportFacts) -> OfflineDrainOutcome {
    let wanted = report_request(report, user_id);
    // `path` est relatif à la racine de Jellyfin, paramètres déjà encodés compris.
    let method = if wanted.method == "DELETE" {
        HttpMethod::Delete
    } else {
        HttpMethod::Post
    };
    let mut request = JellyfinRequest::new(method, format!("/{}", wanted.path)).telemetry();
    if let Some(body) = &wanted.body {
        request = request.json(&WireBody::from(body));
    }
    match jellyfin.send(request).await {
        Ok(response) => drain_outcome(Some(f64::from(response.status))),
        Err(error) => drain_outcome(error.status().map(f64::from)),
    }
}
