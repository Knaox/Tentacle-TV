//! En direct : les ENTRÉES d'une playlist — les lire par pages, en ajouter à
//! la fin, réécrire la fin pour changer l'ordre.

use serde_json::Value;

use super::direct::{Direct, NOT_FOUND};
use crate::door::Refusal;
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::octave::js;
use crate::octave::library::normalize_id;
use crate::octave::library::playlist_order::{PlaylistEntryRef, keeping_all, plan_rewrite};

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
/// puis des DOUBLONS (1 500 → 2 033 entrées au glisser, relevé de perf). Pas vu à temps : la suite continue, et le
/// total VU devient la base des lots suivants (vague 4M : un autre client a écrit pendant ce temps — sinon chaque lot
/// attendait 10 s pour rien, comme au serveur, `playlistWrites.ts › settle`).
async fn settle(direct: &Direct, id: &str, expected: usize) -> usize {
    let path = format!("/Playlists/{id}/Items");
    let query = [
        ("StartIndex", "0"),
        ("Limit", "1"),
        ("Fields", ""),
        ("EnableImages", "false"),
    ];
    let mut seen = expected;
    for _ in 0..SETTLE_ATTEMPTS {
        match direct.items(&path, &query).await {
            Ok((_, total)) if total == expected => return expected,
            Ok((_, total)) => {
                seen = total;
                direct.timers.wait(SETTLE_STEP_MS).await;
            }
            Err(_) => return expected,
        }
    }
    seen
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
            *count = settle(direct, id, *count + batch.len()).await;
        }
    }
    Ok(())
}

/// Les pauses avant chaque essai de remise, la première aussitôt (`playlistWrites.ts › PUT_BACK_PAUSES_MS`) : une
/// minute en tout, Jellyfin lent ou en panne passagère.
const PUT_BACK_PAUSES_MS: [u64; 5] = [0, 1_000, 3_000, 10_000, 30_000];

/// Un lot refusé EN ROUTE (vague 4M, M-19) : ce qui manque à `wanted`, relu chez Jellyfin, revient à la fin dans
/// l'ordre voulu — la fin déjà retirée n'est jamais perdue. Au mieux : la réécriture est de toute façon refusée.
async fn put_back(direct: &Direct, id: &str, wanted: &[String]) {
    for pause in PUT_BACK_PAUSES_MS {
        if pause > 0 {
            direct.timers.wait(pause).await;
        }
        let Ok(there) = entry_refs(direct, id).await else {
            continue;
        };
        let mut missing: Vec<String> = Vec::new();
        for item in wanted {
            if !there.iter().any(|entry| entry.item_id == *item) && !missing.contains(item) {
                missing.push(item.clone());
            }
        }
        if missing.is_empty() || append(direct, id, &missing, None).await.is_ok() {
            return;
        }
    }
}

/// Passe de `current` à `desired` en réécrivant la fin, chaque écriture vue par Jellyfin avant la suivante ; relue à
/// la fin et reprise si l'ordre voulu n'y est pas. Une réécriture ne retire JAMAIS un titre (M-19) : un élément que
/// l'ordre voulu ignore — posé entre deux lectures par le serveur, son extension ou un autre client — est gardé
/// (`keeping_all`), et un lot refusé en route remet ce qui était déjà parti (`put_back`).
pub(super) async fn rewrite_to(
    direct: &Direct,
    id: &str,
    current: &[PlaylistEntryRef],
    desired: &[String],
) -> Result<(), Refusal> {
    let mut now = current.to_vec();
    let mut wanted = keeping_all(current, desired);
    for _ in 0..REWRITE_ROUNDS {
        let Some(plan) = plan_rewrite(&now, &wanted) else {
            return Ok(());
        };
        let path = format!("/Playlists/{id}/Items");
        let careful = now.len().max(wanted.len()) >= CAREFUL_FROM;
        let mut count = now.len();
        for batch in plan.remove.chunks(BATCH) {
            let removed = direct
                .jellyfin
                .execute(JellyfinRequest::delete(path.as_str()).query("entryIds", batch.join(",")))
                .await;
            if removed.is_err() {
                put_back(direct, id, &wanted).await;
                return Err(UNAVAILABLE);
            }
            count -= batch.len();
            if careful {
                count = settle(direct, id, count).await;
            }
        }
        if append(direct, id, &plan.append, careful.then_some(count))
            .await
            .is_err()
        {
            put_back(direct, id, &wanted).await;
            return Err(UNAVAILABLE);
        }
        if !careful {
            return Ok(());
        }
        now = entry_refs(direct, id).await?;
        if now.len() == wanted.len() && now.iter().zip(&wanted).all(|(entry, item)| entry.item_id == *item) {
            return Ok(());
        }
        wanted = keeping_all(&now, &wanted);
    }
    Err(UNAVAILABLE)
}
