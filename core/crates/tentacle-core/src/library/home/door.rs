//! Ce que la porte rend de l'accueil (`library.*`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::latest::{
    LatestAdditionsPart, group_latest_by_runs, latest_additions_caption, latest_additions_detail_query,
    latest_additions_season_id, library_has_no_titles,
};
use super::layout::{
    HomeRowDescriptor, LibraryRef, first_served_reco_row_key, is_home_row_available, is_home_row_offered,
    merge_hidden_home_rows, move_row, reconcile_home_rows, served_reco_key, visible_home_rows,
};
use super::next_up::{
    NextUpSources, StaleSuggestion, assemble_next_up, build_smart_next_up, dedup_resume_by_series,
    filter_next_up_against_resume, find_stale_suggestions, realign_next_up,
};
use crate::jellyfin::models::{LibraryView, MediaItem};

type Rows = Vec<HomeRowDescriptor>;
type Items = Vec<MediaItem>;
type Successors = BTreeMap<String, Option<MediaItem>>;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum HomeIntent {
    /// La mise en page gardée, réconciliée avec les bibliothèques du compte.
    #[serde(rename = "homeRowsReconcile", rename_all = "camelCase")]
    HomeRowsReconcile {
        stored: Rows,
        libraries: Vec<LibraryRef>,
        #[ts(optional = nullable)]
        anchor_new_libraries: Option<bool>,
        #[ts(optional = nullable)]
        catalog: Option<Rows>,
    },
    /// Les rangées que ce serveur sait servir et offrir.
    #[serde(rename = "homeRowsVisible")]
    HomeRowsVisible {
        rows: Rows,
        #[ts(optional = nullable)]
        catalog: Option<Rows>,
        #[ts(optional = nullable)]
        capabilities: Option<Vec<String>>,
    },
    /// La mise en page entière après une édition de sa partie visible.
    #[serde(rename = "homeRowsMergeHidden")]
    HomeRowsMergeHidden {
        full: Rows,
        visible: Rows,
        #[ts(optional = nullable)]
        catalog: Option<Rows>,
    },
    /// Une rangée est-elle servie, et offerte ?
    #[serde(rename = "homeRowState")]
    HomeRowState {
        key: String,
        #[ts(optional = nullable)]
        catalog: Option<Rows>,
        #[ts(optional = nullable)]
        capabilities: Option<Vec<String>>,
    },
    /// La rangée de la page reco qui répond à une clé de la mise en page.
    #[serde(rename = "homeServedRecoRow", rename_all = "camelCase")]
    HomeServedRecoRow {
        #[ts(optional = nullable, type = "Array<unknown>")]
        rows: Option<Vec<Value>>,
        layout_key: String,
    },
    /// La première rangée de recommandation allumée que la page reco sert.
    #[serde(rename = "homeFirstServedRecoRow", rename_all = "camelCase")]
    HomeFirstServedRecoRow { rows: Rows, served_row_keys: Vec<String> },
    #[serde(rename = "homeRowMove")]
    HomeRowMove {
        rows: Rows,
        #[ts(type = "number")]
        from: i64,
        #[ts(type = "number")]
        to: i64,
    },
    /// « Reprendre » : jamais un titre vu, un épisode par série.
    #[serde(rename = "resumeRow")]
    ResumeRow { items: Items },
    /// Les suggestions de Jellyfin qui ne dépassent pas l'ancre de leur série.
    #[serde(rename = "nextUpStale")]
    NextUpStale {
        primary: Items,
        engaged: Items,
        #[ts(optional = nullable)]
        limit: Option<usize>,
    },
    /// Pour chaque série engagée, son premier épisode non vu après l'ancre.
    #[serde(rename = "nextUpSmart")]
    NextUpSmart {
        unwatched: Items,
        engaged: Items,
        #[ts(optional = nullable)]
        limit: Option<usize>,
    },
    /// Les suggestions, les périmées remplacées par leur successeur.
    #[serde(rename = "nextUpRealign")]
    NextUpRealign {
        items: Items,
        engaged: Items,
        successors: Successors,
    },
    #[serde(rename = "nextUpAgainstResume", rename_all = "camelCase")]
    NextUpAgainstResume { next_up: Items, resume: Items },
    /// La rangée « Prochains épisodes », montée ; une source absente n'a pas
    /// encore répondu.
    #[serde(rename = "nextUpRow")]
    NextUpRow {
        #[ts(optional = nullable)]
        primary: Option<Items>,
        #[ts(optional = nullable)]
        unwatched: Option<Items>,
        #[ts(optional = nullable)]
        engaged: Option<Items>,
        #[serde(default)]
        successors: Successors,
        #[ts(optional = nullable)]
        resume: Option<Items>,
    },
    /// « Derniers ajouts » d'une bibliothèque de séries : les épisodes
    /// consécutifs d'une série en une carte.
    #[serde(rename = "latestRuns")]
    LatestRuns {
        items: Items,
        #[ts(optional = nullable)]
        limit: Option<usize>,
    },
    /// Ce que des cartes des « Derniers ajouts » disent apporter.
    #[serde(rename = "latestCaptions")]
    LatestCaptions { items: Items },
    /// Le compte n'a-t-il AUCUN titre ?
    #[serde(rename = "libraryEmpty")]
    LibraryEmpty {
        #[ts(optional = nullable)]
        libraries: Option<Vec<LibraryView>>,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HomeRowState {
    pub available: bool,
    pub offered: bool,
}

/// La rangée de la page reco trouvée (`null` : aucune), et la clé cherchée.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ServedRecoRow {
    pub key: String,
    #[ts(type = "unknown")]
    pub row: Option<Value>,
}

/// La légende d'une carte des « Derniers ajouts », et où sa fiche s'ouvre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LatestCaption {
    pub parts: Option<Vec<LatestAdditionsPart>>,
    pub season_id: Option<String>,
    pub detail_query: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum HomeAnswer {
    #[serde(rename = "homeRowsReconcile")]
    HomeRowsReconcile(Rows),
    #[serde(rename = "homeRowsVisible")]
    HomeRowsVisible(Rows),
    #[serde(rename = "homeRowsMergeHidden")]
    HomeRowsMergeHidden(Rows),
    #[serde(rename = "homeRowState")]
    HomeRowState(HomeRowState),
    #[serde(rename = "homeServedRecoRow")]
    HomeServedRecoRow(ServedRecoRow),
    #[serde(rename = "homeFirstServedRecoRow")]
    HomeFirstServedRecoRow(Option<String>),
    #[serde(rename = "homeRowMove")]
    HomeRowMove(Rows),
    #[serde(rename = "resumeRow")]
    ResumeRow(Items),
    #[serde(rename = "nextUpStale")]
    NextUpStale(Vec<StaleSuggestion>),
    #[serde(rename = "nextUpSmart")]
    NextUpSmart(Items),
    #[serde(rename = "nextUpRealign")]
    NextUpRealign(Items),
    #[serde(rename = "nextUpAgainstResume")]
    NextUpAgainstResume(Items),
    #[serde(rename = "nextUpRow")]
    NextUpRow(Items),
    #[serde(rename = "latestRuns")]
    LatestRuns(Items),
    #[serde(rename = "latestCaptions")]
    LatestCaptions(Vec<LatestCaption>),
    #[serde(rename = "libraryEmpty")]
    LibraryEmpty(bool),
}

pub fn handle(intent: HomeIntent) -> HomeAnswer {
    use HomeIntent as I;
    match intent {
        I::HomeRowsReconcile {
            stored,
            libraries,
            anchor_new_libraries,
            catalog,
        } => HomeAnswer::HomeRowsReconcile(reconcile_home_rows(
            &stored,
            &libraries,
            anchor_new_libraries == Some(true),
            catalog.as_deref(),
        )),
        I::HomeRowsVisible {
            rows,
            catalog,
            capabilities,
        } => HomeAnswer::HomeRowsVisible(visible_home_rows(&rows, catalog.as_deref(), capabilities.as_deref())),
        I::HomeRowsMergeHidden { full, visible, catalog } => {
            HomeAnswer::HomeRowsMergeHidden(merge_hidden_home_rows(&full, &visible, catalog.as_deref()))
        }
        I::HomeRowState {
            key,
            catalog,
            capabilities,
        } => HomeAnswer::HomeRowState(HomeRowState {
            available: is_home_row_available(&key, catalog.as_deref()),
            offered: is_home_row_offered(&key, capabilities.as_deref()),
        }),
        I::HomeServedRecoRow { rows, layout_key } => {
            let key = served_reco_key(&layout_key).to_owned();
            let row = rows
                .unwrap_or_default()
                .into_iter()
                .find(|row| row.get("key").and_then(Value::as_str) == Some(key.as_str()));
            HomeAnswer::HomeServedRecoRow(ServedRecoRow { key, row })
        }
        I::HomeFirstServedRecoRow { rows, served_row_keys } => {
            HomeAnswer::HomeFirstServedRecoRow(first_served_reco_row_key(&rows, &served_row_keys))
        }
        I::HomeRowMove { rows, from, to } => HomeAnswer::HomeRowMove(move_row(&rows, from, to)),
        I::ResumeRow { items } => HomeAnswer::ResumeRow(dedup_resume_by_series(&items)),
        I::NextUpStale {
            primary,
            engaged,
            limit,
        } => HomeAnswer::NextUpStale(find_stale_suggestions(&primary, &engaged, limit.unwrap_or(4))),
        I::NextUpSmart {
            unwatched,
            engaged,
            limit,
        } => HomeAnswer::NextUpSmart(build_smart_next_up(&unwatched, &engaged, limit.unwrap_or(12))),
        I::NextUpRealign {
            items,
            engaged,
            successors,
        } => HomeAnswer::NextUpRealign(realign_next_up(&items, &engaged, &successors)),
        I::NextUpAgainstResume { next_up, resume } => {
            HomeAnswer::NextUpAgainstResume(filter_next_up_against_resume(&next_up, &resume))
        }
        I::NextUpRow {
            primary,
            unwatched,
            engaged,
            successors,
            resume,
        } => HomeAnswer::NextUpRow(assemble_next_up(&NextUpSources {
            primary: primary.as_deref(),
            unwatched: unwatched.as_deref(),
            engaged: engaged.as_deref(),
            successors: &successors,
            resume: resume.as_deref(),
        })),
        I::LatestRuns { items, limit } => HomeAnswer::LatestRuns(group_latest_by_runs(&items, limit.unwrap_or(16))),
        I::LatestCaptions { items } => HomeAnswer::LatestCaptions(
            items
                .iter()
                .map(|item| LatestCaption {
                    parts: latest_additions_caption(item),
                    season_id: latest_additions_season_id(item).map(str::to_owned),
                    detail_query: latest_additions_detail_query(item),
                })
                .collect(),
        ),
        I::LibraryEmpty { libraries } => HomeAnswer::LibraryEmpty(library_has_no_titles(libraries.as_deref())),
    }
}
