//! Le total d'une playlist sur sa CARTE (liste des playlists, étagères, rail) — `pendingMerge.ts` ›
//! `playlistTrackTotal` : les titres de Jellyfin et ses ajouts encore EN ATTENTE de l'extension de musique (titres
//! hors bibliothèque, confiés par un import) — ceux que sa page montre déjà à leur place. Sans eux, une playlist de
//! 189 titres en annonçait 154 (28/10). La carte n'a pas les entrées : une attente dont le titre est arrivé dans
//! Jellyfin cesse d'attendre d'elle-même.
//!
//! Les attentes du compte sont lues UNE fois pour toutes les cartes, gardées 30 s, relues après un geste sur une
//! playlist (`playlist_add::notify_changed`) ; leur arrivée redessine les fenêtres. Sans extension : aucune.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{App, Global};
use serde_json::{Value, json};
use tentacle_gpui_kit::engine;

use super::door;

/// Le temps qu'une lecture des attentes reste juste.
const FRESH: Duration = Duration::from_secs(30);

#[derive(Default)]
struct PendingTotals {
    /// Par playlist : ses ajouts en attente.
    waiting: HashMap<String, i64>,
    /// La dernière lecture (`None` : jamais, ou rendue périmée par un geste).
    read_at: Option<Instant>,
    asking: bool,
}

impl Global for PendingTotals {}

/// `playlistTrackTotal`, la part des attentes : les ajouts (`playlistAdd`) que l'extension tient pour chaque playlist.
fn count_by_playlist(items: &[Value]) -> HashMap<String, i64> {
    let mut waiting = HashMap::new();
    for item in items.iter().filter(|item| item["kind"] == "playlistAdd") {
        if let Some(playlist) = item["playlistId"].as_str() {
            *waiting.entry(playlist.to_owned()).or_insert(0) += 1;
        }
    }
    waiting
}

fn refresh(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let state = cx.default_global::<PendingTotals>();
    let fresh = state.read_at.is_some_and(|at| at.elapsed() < FRESH);
    if fresh || state.asking {
        return;
    }
    state.asking = true;
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let told = door::ask(&client, json!({ "type": "extension", "call": "pending" })).await;
        let items = told
            .ok()
            .and_then(|told| told["items"].as_array().cloned())
            .unwrap_or_default();
        cx.update(|cx| {
            let waiting = count_by_playlist(&items);
            let state = cx.default_global::<PendingTotals>();
            let changed = state.waiting != waiting;
            (state.waiting, state.read_at, state.asking) = (waiting, Some(Instant::now()), false);
            if changed {
                cx.refresh_windows();
            }
        });
    })
    .detach();
}

/// Le total à dire sur la carte de la playlist `id` (`track_count` : celui de Jellyfin). Demande une lecture des
/// attentes si la dernière est périmée : la carte se redessine à son arrivée.
pub fn total(id: &str, track_count: Option<f64>, cx: &mut App) -> i64 {
    refresh(cx);
    let waiting = cx
        .default_global::<PendingTotals>()
        .waiting
        .get(id)
        .copied()
        .unwrap_or(0);
    track_count.unwrap_or(0.0) as i64 + waiting
}

/// Un geste a changé une playlist (ajout, retrait, import) : la prochaine carte relit les attentes.
pub fn stale(cx: &mut App) {
    cx.default_global::<PendingTotals>().read_at = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seuls_les_ajouts_a_une_playlist_comptent_chacun_pour_la_sienne() {
        let items = [
            json!({ "kind": "playlistAdd", "playlistId": "p1" }),
            json!({ "kind": "playlistAdd", "playlistId": "p1" }),
            json!({ "kind": "playlistAdd", "playlistId": "p2" }),
            json!({ "kind": "like" }),
            json!({ "kind": "playlistAdd" }),
        ];
        let waiting = count_by_playlist(&items);
        assert_eq!(waiting.get("p1"), Some(&2));
        assert_eq!(waiting.get("p2"), Some(&1));
        assert_eq!(waiting.len(), 2);
    }
}
