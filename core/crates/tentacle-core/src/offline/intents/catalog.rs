//! Sur la porte : le CATALOGUE LOCAL — les titres gardés regroupés, les mises
//! en avant, l'épisode voisin, la synthèse des transferts — et la lecture
//! d'un titre gardé (position, seuil « vu », échec classé).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::door::Refusal;
use crate::offline::rules::catalog::{
    self, OfflineCatalogEntry, OfflineGroups, OfflineLiveReading, OfflineLocalEpisodeNavigation, OfflineOverview,
    OfflineOverviewEntry, OfflineSeriesGroup,
};
use crate::offline::rules::connectivity::{self, OfflineWifiOnlyAction, OfflineWifiOnlyContext};
use crate::offline::rules::local_playback::{self, OfflineLocalPlaybackState, OfflinePlaybackFailure};

/// Ce qu'on met en avant dans la page du hors ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineHighlight {
    /// Les titres entamés, à reprendre.
    Resume,
    /// La bannière.
    Hero,
    /// Les prochains épisodes.
    NextUp,
}

/// L'avancement en direct d'un transfert, par fichier.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLiveEntry {
    pub file_id: f64,
    #[serde(flatten)]
    #[ts(flatten)]
    pub reading: OfflineLiveReading,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineCatalogIntent {
    /// Les titres gardés rangés : films, saisons, et les saisons par série.
    #[serde(rename = "groupEntries")]
    GroupEntries { entries: Vec<OfflineCatalogEntry> },
    /// Une mise en avant, bornée.
    #[serde(rename = "highlights")]
    Highlights {
        entries: Vec<OfflineCatalogEntry>,
        pick: OfflineHighlight,
        max: f64,
    },
    /// L'épisode d'avant et celui d'après, parmi ceux qui sont sur l'appareil.
    #[serde(rename = "adjacentLocalEpisodes", rename_all = "camelCase")]
    AdjacentLocalEpisodes {
        entries: Vec<OfflineCatalogEntry>,
        #[serde(default)]
        #[ts(optional = nullable)]
        item_id: Option<String>,
    },
    /// La synthèse des transferts (en cours, en attente, prêts, octets).
    #[serde(rename = "summarizeOffline")]
    SummarizeOffline {
        entries: Vec<OfflineOverviewEntry>,
        #[serde(default)]
        live: Vec<OfflineLiveEntry>,
    },
    /// Où en est la lecture d'un titre gardé : la position à ranger, et « vu ».
    #[serde(rename = "localPlaybackState", rename_all = "camelCase")]
    LocalPlaybackState {
        seconds: f64,
        duration_seconds: f64,
        #[serde(default)]
        #[ts(optional = nullable)]
        threshold_pct: Option<f64>,
    },
    /// Un échec de lecture : fichier local abîmé, absent, ou autre chose.
    #[serde(rename = "classifyLocalPlaybackFailure", rename_all = "camelCase")]
    ClassifyLocalPlaybackFailure {
        is_local_playback: bool,
        #[serde(default)]
        #[ts(optional = nullable)]
        local_file_present: Option<bool>,
        #[serde(default)]
        #[ts(optional = nullable)]
        detail: Option<String>,
    },
    /// « En Wi-Fi seulement » : suspendre, reprendre, ne rien faire.
    #[serde(rename = "wifiOnlyAction")]
    WifiOnlyAction { context: OfflineWifiOnlyContext },
}

/// Les titres gardés, rangés pour la page.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineGroupedEntries {
    pub groups: OfflineGroups,
    /// Les saisons de `groups`, réunies par série.
    pub series: Vec<OfflineSeriesGroup>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineCatalogAnswer {
    #[serde(rename = "groupEntries")]
    GroupEntries(Box<OfflineGroupedEntries>),
    #[serde(rename = "highlights")]
    Highlights(Vec<OfflineCatalogEntry>),
    #[serde(rename = "adjacentLocalEpisodes")]
    AdjacentLocalEpisodes(Box<OfflineLocalEpisodeNavigation>),
    #[serde(rename = "summarizeOffline")]
    SummarizeOffline(Box<OfflineOverview>),
    #[serde(rename = "localPlaybackState")]
    LocalPlaybackState(OfflineLocalPlaybackState),
    #[serde(rename = "classifyLocalPlaybackFailure")]
    ClassifyLocalPlaybackFailure(OfflinePlaybackFailure),
    #[serde(rename = "wifiOnlyAction")]
    WifiOnlyAction(OfflineWifiOnlyAction),
}

pub fn handle(intent: OfflineCatalogIntent) -> Result<OfflineCatalogAnswer, Refusal> {
    Ok(match intent {
        OfflineCatalogIntent::GroupEntries { entries } => {
            let groups = catalog::group_offline_entries(&entries);
            let series = catalog::group_seasons_by_series(&groups.seasons);
            OfflineCatalogAnswer::GroupEntries(Box::new(OfflineGroupedEntries { groups, series }))
        }
        OfflineCatalogIntent::Highlights { entries, pick, max } => OfflineCatalogAnswer::Highlights(match pick {
            OfflineHighlight::Resume => catalog::pick_resume_entries(&entries, max),
            OfflineHighlight::Hero => catalog::pick_hero_entries(&entries, max),
            OfflineHighlight::NextUp => catalog::pick_next_up_entries(&entries, max),
        }),
        OfflineCatalogIntent::AdjacentLocalEpisodes { entries, item_id } => {
            OfflineCatalogAnswer::AdjacentLocalEpisodes(Box::new(catalog::find_adjacent_local_episodes(
                &entries,
                item_id.as_deref(),
            )))
        }
        OfflineCatalogIntent::SummarizeOffline { entries, live } => {
            let reading = |file_id: f64| {
                live.iter()
                    .find(|entry| entry.file_id == file_id)
                    .map(|entry| entry.reading)
            };
            OfflineCatalogAnswer::SummarizeOffline(Box::new(catalog::summarize_offline(&entries, reading)))
        }
        OfflineCatalogIntent::LocalPlaybackState {
            seconds,
            duration_seconds,
            threshold_pct,
        } => OfflineCatalogAnswer::LocalPlaybackState(local_playback::local_playback_state(
            seconds,
            duration_seconds,
            threshold_pct,
        )),
        OfflineCatalogIntent::ClassifyLocalPlaybackFailure {
            is_local_playback,
            local_file_present,
            detail,
        } => OfflineCatalogAnswer::ClassifyLocalPlaybackFailure(local_playback::classify_local_playback_failure(
            is_local_playback,
            local_file_present,
            detail.as_deref(),
        )),
        OfflineCatalogIntent::WifiOnlyAction { context } => {
            OfflineCatalogAnswer::WifiOnlyAction(connectivity::wifi_only_action(&context))
        }
    })
}
