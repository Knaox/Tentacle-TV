//! Les MORCEAUX de la photo : les images du titre (disposition d'aujourd'hui), les personnes, les
//! planches trickplay de la largeur la plus proche de 320, et les passages résolus du serveur.

use serde_json::Value;

use super::fetch::{bytes, image_request, image_to};
use crate::context::CoreContext;
use crate::jellyfin::{JellyfinClient, JellyfinRequest, JellyfinRoute};
use crate::offline::engine::files::Volume;
use crate::offline::engine::meta::save_bytes;
use crate::offline::engine::paths::media_file_exists;
use crate::offline::rules::js_json::js_json_parse;
use crate::offline::rules::snapshot::plausible_contract;
use crate::playback::trickplay::{TrickplayManifest, get_trickplay_tile_count, pick_best_trickplay_width};

/// Au plus tant de personnes photographiées par titre (le générique de la fiche en montre moins).
const PEOPLE_MAX: usize = 40;
/// Garde-fou : au-delà, le manifeste ment ou le titre est aberrant (`trickplay.ts`).
const MAX_SHEETS: f64 = 2_000.0;

/// Les images du titre : son affiche, le décor et le logo (ceux de la SÉRIE pour un épisode),
/// l'affiche de la série. Rend ce qui a réussi.
pub async fn images(
    jellyfin: &JellyfinClient,
    volume: &Volume,
    item_id: &str,
    series_id: Option<&str>,
) -> Vec<&'static str> {
    let dir = format!("meta/{item_id}");
    let visual = series_id.unwrap_or(item_id);
    let mut done = Vec::new();
    let wanted = [
        (item_id, "Primary", ("maxWidth", "600"), "Jpg", "primary.jpg", "primary"),
        (
            visual,
            "Backdrop",
            ("maxWidth", "1280"),
            "Jpg",
            "backdrop.jpg",
            "backdrop",
        ),
        (visual, "Logo", ("maxWidth", "800"), "Png", "logo.png", "logo"),
    ];
    for (owner, kind, bound, format, name, label) in wanted {
        let rel = format!("{dir}/{name}");
        if image_to(jellyfin, image_request(owner, kind, bound, format), volume, &rel, false).await {
            done.push(label);
        }
    }
    if let Some(series) = series_id {
        let request = image_request(series, "Primary", ("maxWidth", "600"), "Jpg");
        if image_to(jellyfin, request, volume, &format!("{dir}/series-primary.jpg"), false).await {
            done.push("seriesPrimary");
        }
    }
    done
}

/// La photo de chaque personne citée (une fois pour toutes : partagée entre les titres).
pub async fn people(jellyfin: &JellyfinClient, volume: &Volume, people: &[&Value]) -> usize {
    let mut seen: Vec<&str> = Vec::new();
    let mut taken = 0;
    for person in people {
        let id = person.get("Id").and_then(Value::as_str).unwrap_or("");
        let has_image = person
            .get("PrimaryImageTag")
            .and_then(Value::as_str)
            .is_some_and(|tag| !tag.is_empty());
        let path_safe = !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !has_image || !path_safe || seen.contains(&id) {
            continue;
        }
        seen.push(id);
        if seen.len() > PEOPLE_MAX {
            break;
        }
        let request = image_request(id, "Primary", ("maxHeight", "300"), "Jpg");
        if image_to(jellyfin, request, volume, &format!("meta/people/{id}.jpg"), true).await {
            taken += 1;
        }
    }
    taken
}

/// Les planches trickplay (`meta/<id>/trickplay/<largeur>/<n>.jpg`) et leur résumé
/// (`trickplay.json` : source, largeur, géométrie). Rend le nombre de planches sur le disque.
pub async fn trickplay(jellyfin: &JellyfinClient, volume: &Volume, item_id: &str, item: &Value) -> usize {
    let manifest: Option<TrickplayManifest> = item
        .get("Trickplay")
        .and_then(|manifest| serde_json::from_value(manifest.clone()).ok());
    let source = item.pointer("/MediaSources/0/Id").and_then(Value::as_str);
    let Some(selection) = pick_best_trickplay_width(manifest.as_ref(), source, None) else {
        return 0;
    };
    let sheets = get_trickplay_tile_count(&selection.info);
    if !(sheets > 0.0 && sheets <= MAX_SHEETS) {
        return 0;
    }
    let width = selection.width.trunc();
    let direct = jellyfin.access().route == JellyfinRoute::Direct;
    let mut on_disk = 0;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = sheets as u32;
    for index in 0..count {
        let rel = format!("meta/{item_id}/trickplay/{width}/{index}.jpg");
        if media_file_exists(volume, &rel) {
            on_disk += 1;
            continue;
        }
        // Le relais de Tentacle sert `/items/…/trickplay/…` ; Jellyfin en direct, SA route.
        let path = if direct {
            format!("/Videos/{item_id}/Trickplay/{width}/{index}.jpg")
        } else {
            format!("/items/{item_id}/trickplay/{width}/{index}.jpg")
        };
        let request = JellyfinRequest::get(path).query("mediaSourceId", selection.media_source_id.as_str());
        if let Some(body) = bytes(jellyfin, request).await
            && save_bytes(volume, &rel, &body)
        {
            on_disk += 1;
        }
    }
    if on_disk > 0
        && let Ok(summary) = serde_json::to_vec(&selection)
    {
        let _ = save_bytes(volume, &format!("meta/{item_id}/trickplay.json"), &summary);
    }
    on_disk
}

/// Les passages résolus (`meta/<id>/segments.json`) : le contrat du serveur tel quel ; en direct, ce
/// que le cœur résout lui-même depuis Jellyfin.
pub async fn segments(context: &CoreContext, volume: &Volume, item_id: &str) -> bool {
    let Ok(Some(resolved)) = crate::playback::segments::load_playback_segments(context, item_id).await else {
        return false;
    };
    let Ok(body) = serde_json::to_vec(&resolved) else {
        return false;
    };
    let plausible = js_json_parse(&String::from_utf8_lossy(&body)).is_some_and(|raw| plausible_contract(&raw));
    plausible && save_bytes(volume, &format!("meta/{item_id}/segments.json"), &body)
}
