//! Ce que la porte rend des données du compte (`library.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::watchlist::{
    RemainingInfo, WatchStage, WatchlistSummary, filter_by_watch_stage, parse_watch_stage_filter, resume_queue,
    summarize_watchlist, watch_progress, watch_remaining, watch_stage,
};
use crate::jellyfin::models::MediaItem;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum AccountIntent {
    /// Où en est chaque titre d'une liste (Ma liste, Mes favoris), et son bilan.
    #[serde(rename = "watchlistProgress")]
    WatchlistProgress { items: Vec<MediaItem> },
    /// Les titres d'une étape (« new », « inProgress », « watched » ; autre : tous).
    #[serde(rename = "watchlistStage")]
    WatchlistStage {
        items: Vec<MediaItem>,
        #[ts(optional = nullable)]
        stage: Option<String>,
    },
    /// La file « à reprendre » d'une liste.
    #[serde(rename = "watchlistResumeQueue")]
    WatchlistResumeQueue {
        items: Vec<MediaItem>,
        #[ts(optional = nullable)]
        limit: Option<usize>,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WatchProgressView {
    pub stage: WatchStage,
    pub progress: Option<f64>,
    pub remaining: Option<RemainingInfo>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WatchlistProgress {
    pub items: Vec<WatchProgressView>,
    pub summary: WatchlistSummary,
}

/// Les titres d'une étape, et l'étape lue (« all » si elle n'en est pas une).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WatchlistStage {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub filter: crate::wire::FixedStr,
    pub items: Vec<MediaItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum AccountAnswer {
    #[serde(rename = "watchlistProgress")]
    WatchlistProgress(WatchlistProgress),
    #[serde(rename = "watchlistStage")]
    WatchlistStage(WatchlistStage),
    #[serde(rename = "watchlistResumeQueue")]
    WatchlistResumeQueue(Vec<MediaItem>),
}

pub fn handle(intent: AccountIntent) -> AccountAnswer {
    match intent {
        AccountIntent::WatchlistProgress { items } => AccountAnswer::WatchlistProgress(WatchlistProgress {
            summary: summarize_watchlist(&items),
            items: items
                .iter()
                .map(|item| WatchProgressView {
                    stage: watch_stage(item),
                    progress: watch_progress(item),
                    remaining: watch_remaining(item),
                })
                .collect(),
        }),
        AccountIntent::WatchlistStage { items, stage } => {
            let stage = parse_watch_stage_filter(stage.as_deref());
            AccountAnswer::WatchlistStage(WatchlistStage {
                filter: match stage {
                    None => "all",
                    Some(WatchStage::New) => "new",
                    Some(WatchStage::InProgress) => "inProgress",
                    Some(WatchStage::Watched) => "watched",
                },
                items: filter_by_watch_stage(&items, stage),
            })
        }
        AccountIntent::WatchlistResumeQueue { items, limit } => {
            AccountAnswer::WatchlistResumeQueue(resume_queue(&items, limit.unwrap_or(12)))
        }
    }
}
