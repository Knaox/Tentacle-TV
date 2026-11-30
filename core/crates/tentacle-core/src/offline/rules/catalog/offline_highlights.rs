//! Les mises en avant du catalogue hors ligne : ce que la rangée « Reprendre »,
//! le bandeau de l'accueil local et le bouton de lecture d'une série
//! choisissent parmi les titres COMPLETS.
//!
//! Portage à l'identique de `catalog/offlineHighlights.ts` (offline-core).
//! Tout est pur et trié de façon stable, pour que l'écran ne saute pas d'un
//! rendu à l'autre : dernier repris d'abord (`lastPlayedAt`), puis dernier
//! ajouté (`createdAt`), les dates nulles en fin.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::entry::{OfflineCatalogEntry, slice_end, sort_order};
use super::offline_groups::{by_episode_number, series_key_of_entry};
use crate::offline::rules::js_math::js_max;

/// Un titre complet, entamé et pas encore vu.
pub fn is_in_progress(entry: &OfflineCatalogEntry) -> bool {
    entry.is_complete() && !entry.played && entry.position_ticks > 0.0
}

/// Ticks restants avant la fin ; 0 sans durée connue.
pub fn remaining_ticks(entry: &OfflineCatalogEntry) -> f64 {
    let runtime = entry.runtime_ticks.unwrap_or(0.0);
    if runtime <= 0.0 {
        0.0
    } else {
        js_max(0.0, runtime - entry.position_ticks)
    }
}

fn by_added(a: &OfflineCatalogEntry, b: &OfflineCatalogEntry) -> Ordering {
    sort_order(b.created_at - a.created_at)
}

/// Dernier repris d'abord, puis dernier ajouté ; sans date de lecture → après.
fn by_recency(a: &OfflineCatalogEntry, b: &OfflineCatalogEntry) -> Ordering {
    let played = b.last_played_at.unwrap_or(-1.0) - a.last_played_at.unwrap_or(-1.0);
    if played == 0.0 {
        by_added(a, b)
    } else {
        sort_order(played)
    }
}

fn sorted<'a>(
    entries: impl Iterator<Item = &'a OfflineCatalogEntry>,
    order: fn(&OfflineCatalogEntry, &OfflineCatalogEntry) -> Ordering,
) -> Vec<&'a OfflineCatalogEntry> {
    let mut list: Vec<&OfflineCatalogEntry> = entries.collect();
    list.sort_by(|a, b| order(a, b));
    list
}

/// Les titres à reprendre, du plus récent au plus ancien (`max` : 12 par défaut).
pub fn pick_resume_entries(entries: &[OfflineCatalogEntry], max: f64) -> Vec<OfflineCatalogEntry> {
    let resume = sorted(entries.iter().filter(|entry| is_in_progress(entry)), by_recency);
    resume[..slice_end(resume.len(), max)]
        .iter()
        .map(|entry| (*entry).clone())
        .collect()
}

/// L'INSTANTANÉ de « Reprendre » EN LIGNE (vague 4I, I-12) : les titres que Tentacle y montrait (un
/// épisode par série, `dedup_resume_by_series`), et quand (epoch MILLISECONDES).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineResumeSnapshot {
    pub taken_at: f64,
    pub ids: Vec<String>,
}

/// « Reprendre » HORS LIGNE comme en ligne : les titres entamés que l'instantané montrait, plus ceux
/// que l'appareil a lus APRÈS lui ; UN épisode par série (le plus récemment lu), comme la rangée en
/// ligne. Sans instantané (jamais vu en ligne depuis la mise à jour) : les entamés, un par série.
pub fn pick_resume_entries_since(
    entries: &[OfflineCatalogEntry],
    snapshot: Option<&OfflineResumeSnapshot>,
    max: f64,
) -> Vec<OfflineCatalogEntry> {
    let shown = |entry: &OfflineCatalogEntry| {
        snapshot.is_none_or(|snapshot| {
            snapshot.ids.contains(&entry.item_id) || entry.last_played_at.is_some_and(|at| at > snapshot.taken_at)
        })
    };
    let resume = sorted(
        entries.iter().filter(|entry| is_in_progress(entry) && shown(entry)),
        by_recency,
    );
    let mut keys: Vec<String> = Vec::new();
    let mut out: Vec<OfflineCatalogEntry> = Vec::new();
    for entry in resume {
        let key = highlight_key(entry);
        if !keys.contains(&key) {
            keys.push(key);
            out.push(entry.clone());
        }
    }
    out.truncate(slice_end(out.len(), max));
    out
}

/// Une série ne prend qu'une diapositive ; un film vaut pour lui-même.
fn highlight_key(entry: &OfflineCatalogEntry) -> String {
    if entry.is_episode() {
        format!("series:{}", series_key_of_entry(entry))
    } else {
        format!("item:{}", entry.item_id)
    }
}

/// Les diapositives du bandeau : les reprises d'abord, puis les derniers
/// titres ajoutés pas encore vus, puis les vus — une entrée par série, `max`
/// au plus (5 par défaut). Uniquement des titres complets : le bouton du
/// bandeau doit pouvoir lire.
pub fn pick_hero_entries(entries: &[OfflineCatalogEntry], max: f64) -> Vec<OfflineCatalogEntry> {
    let complete = || entries.iter().filter(|entry| entry.is_complete());
    let resume = sorted(complete().filter(|entry| is_in_progress(entry)), by_recency);
    let fresh = sorted(
        complete().filter(|entry| !is_in_progress(entry) && !entry.played),
        by_added,
    );
    let seen = sorted(complete().filter(|entry| entry.played), by_added);
    let mut out: Vec<OfflineCatalogEntry> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    for entry in resume.into_iter().chain(fresh).chain(seen) {
        let key = highlight_key(entry);
        if keys.contains(&key) {
            continue;
        }
        keys.push(key);
        out.push(entry.clone());
        // La borne se lit APRÈS l'ajout : il y a toujours une diapositive, même pour `max` nul.
        #[allow(clippy::cast_precision_loss)]
        if out.len() as f64 >= max {
            break;
        }
    }
    out
}

/// L'épisode à lire d'une série : l'entamé le plus récent, sinon le premier
/// non vu dans l'ordre de diffusion, sinon le premier — `None` sans épisode.
pub fn pick_series_play_target(episodes: &[OfflineCatalogEntry]) -> Option<OfflineCatalogEntry> {
    let ordered = sorted(episodes.iter(), by_episode_number);
    let in_progress = sorted(
        ordered.iter().copied().filter(|entry| is_in_progress(entry)),
        by_recency,
    );
    in_progress
        .first()
        .or_else(|| ordered.iter().find(|entry| !entry.played))
        .or_else(|| ordered.first())
        .map(|entry| (*entry).clone())
}

/// « À suivre », le jumeau local de la rangée du même nom : pour chaque série
/// dont un épisode a été vu ici, le premier épisode gardé et pas encore vu
/// qui suit le dernier vu (ordre de diffusion). Un épisode entamé n'y figure
/// pas — il est déjà dans « Reprendre » —, ni une série jamais commencée.
/// Séries les plus récemment regardées d'abord (`max` : 12 par défaut).
pub fn pick_next_up_entries(entries: &[OfflineCatalogEntry], max: f64) -> Vec<OfflineCatalogEntry> {
    let mut by_series: Vec<(String, Vec<&OfflineCatalogEntry>)> = Vec::new();
    for entry in entries.iter().filter(|entry| entry.is_complete() && entry.is_episode()) {
        let key = series_key_of_entry(entry);
        match by_series.iter_mut().find(|(known, _)| *known == key) {
            Some((_, list)) => list.push(entry),
            None => by_series.push((key, vec![entry])),
        }
    }
    let mut picks: Vec<(&OfflineCatalogEntry, f64)> = Vec::new();
    for (_, episodes) in by_series {
        let ordered = sorted(episodes.into_iter(), by_episode_number);
        let Some(last_seen) = ordered.iter().rposition(|entry| entry.played) else {
            continue;
        };
        let Some(next) = ordered[last_seen + 1..].iter().find(|entry| !entry.played) else {
            continue;
        };
        if is_in_progress(next) {
            continue;
        }
        // `Math.max(...dates)` : un NaN l'emporte.
        let recency = ordered
            .iter()
            .map(|entry| entry.last_played_at.unwrap_or(-1.0))
            .fold(f64::NEG_INFINITY, js_max);
        picks.push((next, recency));
    }
    // `b.recency - a.recency || byAdded(…)` : zéro ou NaN laissent la main à la date d'ajout.
    picks.sort_by(|a, b| {
        let recency = b.1 - a.1;
        if recency == 0.0 || recency.is_nan() {
            by_added(a.0, b.0)
        } else {
            sort_order(recency)
        }
    });
    picks[..slice_end(picks.len(), max)]
        .iter()
        .map(|(entry, _)| (*entry).clone())
        .collect()
}
