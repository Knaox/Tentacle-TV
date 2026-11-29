//! Où en est chaque titre de MA LISTE : nouveau, en cours, vu ; ce qu'il en
//! reste ; la file « à reprendre ». Portage à l'identique de
//! `packages/api-client/src/utils/watchlistProgress.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::library::detail::iso_date::parse_iso_ms;
use crate::library::js_num::js_round;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum WatchStage {
    New,
    InProgress,
    Watched,
}

const TICKS_PER_MINUTE: f64 = 600_000_000.0;

pub fn watch_stage(item: &MediaItem) -> WatchStage {
    let data = item.user_data.as_ref();
    if data.and_then(|d| d.played) == Some(true) {
        return WatchStage::Watched;
    }
    let started = if item.r#type == "Series" {
        data.and_then(|d| d.play_count).unwrap_or(0) > 0
    } else {
        let percent = data.and_then(|d| d.played_percentage).unwrap_or(0.0);
        data.and_then(|d| d.playback_position_ticks).unwrap_or(0) > 0 || (percent > 0.0 && percent < 100.0)
    };
    if started {
        WatchStage::InProgress
    } else {
        WatchStage::New
    }
}

/// L'avancement d'un titre, de 0 à 100 ; `None` : rien à montrer.
pub fn watch_progress(item: &MediaItem) -> Option<f64> {
    let data = item.user_data.as_ref();
    if data.and_then(|d| d.played) == Some(true) {
        return Some(100.0);
    }
    let percent = data.and_then(|d| d.played_percentage)?;
    (percent.is_finite() && percent > 0.0).then(|| percent.clamp(0.0, 100.0))
}

/// Ce qu'il reste d'un titre en cours : des minutes, ou des épisodes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum RemainingInfo {
    Minutes { value: f64 },
    Episodes { value: i32 },
}

pub fn watch_remaining(item: &MediaItem) -> Option<RemainingInfo> {
    if watch_stage(item) != WatchStage::InProgress {
        return None;
    }
    let data = item.user_data.as_ref();
    if item.r#type == "Series" {
        return data
            .and_then(|d| d.unplayed_item_count)
            .filter(|left| *left > 0)
            .map(|value| RemainingInfo::Episodes { value });
    }
    let total = item.run_time_ticks.unwrap_or(0);
    let position = data.and_then(|d| d.playback_position_ticks).unwrap_or(0);
    if total <= 0 || position <= 0 || position >= total {
        return None;
    }
    Some(RemainingInfo::Minutes {
        value: js_round((total - position) as f64 / TICKS_PER_MINUTE).max(1.0),
    })
}

/// Une ligne de la vue LISTE de Ma liste (`WatchlistRow`, `WatchProgressLine`) : l'étape, la jauge
/// (0 à 100 ; « terminé » : 100), ce qu'il en reste, et la durée d'un film (« 1h 42min »).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WatchlistRowFacts {
    pub stage: WatchStage,
    pub progress: Option<f64>,
    pub remaining: Option<RemainingInfo>,
    pub duration: Option<String>,
}

pub fn watchlist_row_facts(item: &MediaItem) -> WatchlistRowFacts {
    let stage = watch_stage(item);
    WatchlistRowFacts {
        progress: match stage {
            WatchStage::Watched => Some(100.0),
            _ => watch_progress(item),
        },
        remaining: watch_remaining(item),
        duration: (item.r#type == "Movie")
            .then(|| crate::library::remote::hero_text::format_duration(item.run_time_ticks))
            .flatten(),
        stage,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WatchlistSummary {
    pub total: usize,
    pub new: usize,
    pub in_progress: usize,
    pub watched: usize,
}

pub fn summarize_watchlist(items: &[MediaItem]) -> WatchlistSummary {
    let mut summary = WatchlistSummary {
        total: items.len(),
        ..WatchlistSummary::default()
    };
    for item in items {
        match watch_stage(item) {
            WatchStage::New => summary.new += 1,
            WatchStage::InProgress => summary.in_progress += 1,
            WatchStage::Watched => summary.watched += 1,
        }
    }
    summary
}

/// Les titres d'une étape ; `None` (« all ») : tous.
pub fn filter_by_watch_stage(items: &[MediaItem], stage: Option<WatchStage>) -> Vec<MediaItem> {
    items
        .iter()
        .filter(|item| stage.is_none_or(|wanted| watch_stage(item) == wanted))
        .cloned()
        .collect()
}

/// La file « à reprendre » : les titres en cours, le plus récemment lu
/// d'abord ; sans date lisible, en dernier, dans l'ordre reçu.
pub fn resume_queue(items: &[MediaItem], limit: usize) -> Vec<MediaItem> {
    let played_at = |item: &MediaItem| {
        item.user_data
            .as_ref()
            .and_then(|data| data.last_played_date.as_deref())
            .and_then(parse_iso_ms)
    };
    let mut queue: Vec<(Option<i64>, &MediaItem)> = items
        .iter()
        .filter(|item| watch_stage(item) == WatchStage::InProgress)
        .map(|item| (played_at(item), item))
        .collect();
    // `None` est plus petit que toute date : il passe en dernier.
    queue.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    queue.into_iter().take(limit).map(|(_, item)| item.clone()).collect()
}

/// Le filtre d'étape lu dans une adresse : « new », « inProgress »,
/// « watched » ; tout le reste vaut « all » (`None`).
pub fn parse_watch_stage_filter(raw: Option<&str>) -> Option<WatchStage> {
    match raw? {
        "new" => Some(WatchStage::New),
        "inProgress" => Some(WatchStage::InProgress),
        "watched" => Some(WatchStage::Watched),
        _ => None,
    }
}
