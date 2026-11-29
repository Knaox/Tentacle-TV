//! En direct : le PLAN de la musique gardée hors ligne — ce que rend le
//! serveur sous `POST /api/music/offline/plan` (`offline/offlinePlan.ts`) :
//! d'où et sous quelle forme garder chaque titre de la bibliothèque.
//!
//! - Le droit est celui du COMPTE chez Jellyfin (`EnableContentDownloading`,
//!   lu dans sa politique comme le fait le hors ligne des films) : sans lui,
//!   aucun hors ligne (introuvable, comme chez le serveur). Jellyfin le
//!   revérifie lui-même à chaque fichier.
//! - Toujours l'ORIGINAL, tiré par plage (`/Items/<id>/Download`) avec sa
//!   taille exacte : l'Allégé audio est un réglage de l'administration du
//!   serveur, il n'existe pas sans lui.
//! - Un titre que le compte ne voit pas n'est jamais planifié (`refused`).

use std::collections::HashSet;

use serde_json::{Value, json};

use super::direct::{Direct, INVALID, NOT_FOUND};
use crate::door::Refusal;
use crate::octave::js;
use crate::octave::library::mapping::{MusicRow, row_from_item};
use crate::octave::library::{is_jellyfin_id, normalize_id};
use crate::offline::direct::policy::policy_from_user;

/// Au plus par demande (comme la route du serveur).
pub(super) const PLAN_MAX: usize = 200;

/// Une extension de fichier sûre, tirée du conteneur (`containerExt` du serveur).
fn container_ext(format: Option<&Value>) -> String {
    let raw = format
        .and_then(|format| js::text(format.get("container")).or_else(|| js::text(format.get("codec"))))
        .unwrap_or("");
    let first = raw.split(',').next().unwrap_or("").trim().to_lowercase();
    let safe = (1..=5).contains(&first.len()) && first.bytes().all(|byte| byte.is_ascii_alphanumeric());
    if safe { first } else { "audio".to_owned() }
}

fn plan_track(row: &MusicRow) -> Value {
    json!({
        "id": row.id,
        "variant": "original",
        "preset": null,
        "path": format!("/Items/{}/Download", row.id),
        "container": container_ext(row.format.as_ref()),
        "expectedSize": row.size_bytes,
        "estimatedSize": row.size_bytes,
    })
}

pub(super) async fn offline_plan(direct: &Direct, ids: &[String]) -> Result<Value, Refusal> {
    let shaped = !ids.is_empty() && ids.len() <= PLAN_MAX && ids.iter().all(|id| !id.is_empty() && id.len() <= 64);
    if !shaped {
        return Err(INVALID);
    }
    let none: [(&str, &str); 0] = [];
    let me: Value = direct.jellyfin.get("/Users/Me", &none).await?;
    if !policy_from_user(&me).enable_content_downloading {
        return Err(NOT_FOUND);
    }
    let mut wanted: Vec<String> = Vec::new();
    for id in ids.iter().map(|id| normalize_id(id)) {
        if !wanted.contains(&id) {
            wanted.push(id);
        }
    }
    let known: Vec<&str> = wanted
        .iter()
        .map(String::as_str)
        .filter(|id| is_jellyfin_id(id))
        .collect();
    let items = if known.is_empty() {
        Vec::new()
    } else {
        let joined = known.join(",");
        let query = [
            ("Ids", joined.as_str()),
            ("Fields", "MediaSources"),
            ("EnableImages", "false"),
        ];
        direct.items("/Items", &query).await?.0
    };
    let tracks: Vec<Value> = items
        .iter()
        .filter_map(row_from_item)
        .filter(|row| row.kind == "track")
        .map(|row| plan_track(&row))
        .collect();
    let planned: HashSet<&str> = tracks.iter().filter_map(|track| track["id"].as_str()).collect();
    let refused: Vec<&String> = wanted.iter().filter(|id| !planned.contains(id.as_str())).collect();
    Ok(json!({ "tracks": tracks, "refused": refused }))
}
