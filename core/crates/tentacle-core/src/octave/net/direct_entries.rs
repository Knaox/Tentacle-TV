//! En direct : les ENTRÉES d'une playlist — les lire par pages, en ajouter à
//! la fin, réécrire la fin pour changer l'ordre.

use serde_json::Value;

use super::direct::{Direct, NOT_FOUND};
use crate::door::Refusal;
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::octave::js;
use crate::octave::library::normalize_id;
use crate::octave::library::playlist_order::{PlaylistEntryRef, plan_rewrite};

/// Une page d'entrées lue à Jellyfin.
const PAGE: usize = 500;
/// Des lots bornés : Jellyfin refuse une ligne de requête de plus de 8 Kio.
const BATCH: usize = 100;
pub(super) const UNAVAILABLE: Refusal = Refusal("octave_unavailable");

pub(super) fn refusal(error: JellyfinError) -> Refusal {
    match error.status() {
        Some(404) => NOT_FOUND,
        Some(401 | 403) => Refusal("octave_forbidden"),
        _ => Refusal(error.code()),
    }
}

/// Toutes les pages d'entrées d'une playlist, dans l'ordre de Jellyfin.
pub(super) async fn entry_pages(direct: &Direct, id: &str, extra: &[(&str, &str)]) -> Result<Vec<Value>, Refusal> {
    let path = format!("/Playlists/{id}/Items");
    let size = PAGE.to_string();
    let mut all: Vec<Value> = Vec::new();
    loop {
        let start = all.len().to_string();
        let query: Vec<(&str, &str)> = extra
            .iter()
            .copied()
            .chain([("StartIndex", start.as_str()), ("Limit", size.as_str())])
            .collect();
        let (items, _) = direct.items(&path, &query).await?;
        let taken = items.len();
        all.extend(items);
        if taken < PAGE {
            return Ok(all);
        }
    }
}

pub(super) fn entry_id(item: &Value) -> Option<(String, String)> {
    let id = js::text(item.get("Id")).filter(|id| !id.is_empty())?;
    let entry = js::text(item.get("PlaylistItemId"))
        .filter(|entry| !entry.is_empty())
        .unwrap_or(id);
    Some((entry.to_owned(), normalize_id(id)))
}

/// Les entrées réduites à leurs identifiants : de quoi décider d'un ordre.
pub(super) async fn entry_refs(direct: &Direct, id: &str) -> Result<Vec<PlaylistEntryRef>, Refusal> {
    let light = [("Fields", ""), ("EnableImages", "false"), ("EnableUserData", "false")];
    let items = entry_pages(direct, id, &light).await?;
    Ok(items
        .iter()
        .filter_map(entry_id)
        .map(|(entry_id, item_id)| PlaylistEntryRef { entry_id, item_id })
        .collect())
}

/// Ajoute des éléments à la FIN, par lots ; un lot refusé une fois se retente
/// une fois, sauf si Jellyfin a dit non (introuvable, pas le droit).
pub(super) async fn append(direct: &Direct, id: &str, item_ids: &[String]) -> Result<(), Refusal> {
    let path = format!("/Playlists/{id}/Items");
    for batch in item_ids.chunks(BATCH) {
        let request = || {
            JellyfinRequest::post(path.as_str())
                .query("ids", batch.join(","))
                .query("userId", direct.user_id.as_str())
        };
        let mut added = direct.jellyfin.execute(request()).await;
        if added
            .as_ref()
            .is_err_and(|error| !matches!(error.status(), Some(401 | 403 | 404)))
        {
            added = direct.jellyfin.execute(request()).await;
        }
        added.map_err(refusal)?;
    }
    Ok(())
}

/// Passe de `current` à `desired` en réécrivant la fin ; un retrait qui échoue
/// en route remet ce qui était déjà parti.
pub(super) async fn rewrite_to(
    direct: &Direct,
    id: &str,
    current: &[PlaylistEntryRef],
    desired: &[String],
) -> Result<(), Refusal> {
    let Some(plan) = plan_rewrite(current, desired) else {
        return Ok(());
    };
    let path = format!("/Playlists/{id}/Items");
    for (index, batch) in plan.remove.chunks(BATCH).enumerate() {
        let removed = direct
            .jellyfin
            .execute(JellyfinRequest::delete(path.as_str()).query("entryIds", batch.join(",")))
            .await;
        if removed.is_err() {
            let gone = &plan.remove[..index * BATCH];
            let gone_items: Vec<&str> = current
                .iter()
                .filter(|entry| gone.contains(&entry.entry_id))
                .map(|entry| entry.item_id.as_str())
                .collect();
            let back: Vec<String> = plan
                .append
                .iter()
                .filter(|item| gone_items.contains(&item.as_str()))
                .cloned()
                .collect();
            if !back.is_empty() {
                let _ = append(direct, id, &back).await;
            }
            return Err(UNAVAILABLE);
        }
    }
    append(direct, id, &plan.append).await.map_err(|_| UNAVAILABLE)
}
