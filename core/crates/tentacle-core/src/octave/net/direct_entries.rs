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

/// Une relecture du total toutes les 250 ms, 10 s au plus, entre deux écritures (`playlistSettle.ts`).
const SETTLE_STEP_MS: u64 = 250;
const SETTLE_ATTEMPTS: usize = 40;
/// Une réécriture que Jellyfin n'a pas suivie se reprend, deux fois au plus.
const REWRITE_ROUNDS: usize = 3;
/// En direct, l'attente et la relecture valent à partir de 100 entrées (un lot) : mesuré, 60 titres s'écrivent juste
/// sans elles, et le relevé enregistré sur un vrai Jellyfin (`live_tests.rs`, petites playlists) reste celui d'avant.
/// Le serveur, lui, attend à toutes les tailles (`playlistWrites.ts`).
const CAREFUL_FROM: usize = 100;

/// Attend que Jellyfin MONTRE `expected` entrées avant l'écriture suivante (vague 4L) : Jellyfin 10.11 répond avant
/// d'avoir réécrit la playlist, et une écriture partie aussitôt relit un état périmé et l'écrase — des retraits perdus,
/// puis des DOUBLONS (1 500 → 2 033 entrées au glisser, relevé de perf). Pas vu à temps : la suite continue.
async fn settle(direct: &Direct, id: &str, expected: usize) {
    let path = format!("/Playlists/{id}/Items");
    let query = [
        ("StartIndex", "0"),
        ("Limit", "1"),
        ("Fields", ""),
        ("EnableImages", "false"),
    ];
    for _ in 0..SETTLE_ATTEMPTS {
        match direct.items(&path, &query).await {
            Ok((_, total)) if total == expected => return,
            Ok(_) => direct.timers.wait(SETTLE_STEP_MS).await,
            Err(_) => return,
        }
    }
}

/// Ajoute des éléments à la FIN, par lots ; un lot refusé une fois se retente une fois, sauf si Jellyfin a dit non
/// (introuvable, pas le droit). `known` : le nombre d'entrées avant, quand chaque élément est ABSENT — chaque lot
/// attend alors d'être vu avant le suivant.
pub(super) async fn append(
    direct: &Direct,
    id: &str,
    item_ids: &[String],
    known: Option<usize>,
) -> Result<(), Refusal> {
    let path = format!("/Playlists/{id}/Items");
    let mut count = known.filter(|known| known + item_ids.len() >= CAREFUL_FROM);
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
        if let Some(count) = count.as_mut() {
            *count += batch.len();
            settle(direct, id, *count).await;
        }
    }
    Ok(())
}

/// Passe de `current` à `desired` en réécrivant la fin, chaque écriture vue par Jellyfin avant la suivante ; relue à
/// la fin et reprise si l'ordre voulu n'y est pas. Un retrait qui échoue en route remet ce qui était déjà parti.
pub(super) async fn rewrite_to(
    direct: &Direct,
    id: &str,
    current: &[PlaylistEntryRef],
    desired: &[String],
) -> Result<(), Refusal> {
    let mut now = current.to_vec();
    for _ in 0..REWRITE_ROUNDS {
        let Some(plan) = plan_rewrite(&now, desired) else {
            return Ok(());
        };
        let path = format!("/Playlists/{id}/Items");
        let careful = now.len().max(desired.len()) >= CAREFUL_FROM;
        let mut count = now.len();
        for (index, batch) in plan.remove.chunks(BATCH).enumerate() {
            let removed = direct
                .jellyfin
                .execute(JellyfinRequest::delete(path.as_str()).query("entryIds", batch.join(",")))
                .await;
            if removed.is_err() {
                let gone = &plan.remove[..index * BATCH];
                let gone_items: Vec<&str> = now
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
                    let _ = append(direct, id, &back, None).await;
                }
                return Err(UNAVAILABLE);
            }
            count -= batch.len();
            if careful {
                settle(direct, id, count).await;
            }
        }
        append(direct, id, &plan.append, careful.then_some(count))
            .await
            .map_err(|_| UNAVAILABLE)?;
        if !careful {
            return Ok(());
        }
        now = entry_refs(direct, id).await?;
        if now.len() == desired.len() && now.iter().zip(desired).all(|(entry, item)| entry.item_id == *item) {
            return Ok(());
        }
    }
    Err(UNAVAILABLE)
}
