//! Ce que la porte rend d'une collection en mémoire (`library.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::favorites::{
    FavoritesGroup, FavoritesGroupLabel, FavoritesGroupMode, FavoritesSummary, favorites_group_label, group_favorites,
    summarize_favorites,
};
use super::filter::{CollectionFilterInput, CollectionGenre, collection_genres, filter_collection};
use super::tiles::{FavoritesTiles, favorites_tiles};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::account::watchlist::{
    RemainingInfo, WatchStage, WatchlistSummary, filter_by_watch_stage, parse_watch_stage_filter, resume_queue,
    summarize_watchlist, watch_progress, watch_remaining, watch_stage,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum CollectionIntent {
    /// Une collection filtrée et triée (Ma liste, Mes favoris, une saga).
    #[serde(rename = "collectionFilter")]
    CollectionFilter {
        items: Vec<MediaItem>,
        filter: Box<CollectionFilterInput>,
    },
    /// Les genres des titres d'une collection, par ordre alphabétique.
    #[serde(rename = "collectionGenres")]
    CollectionGenres { items: Vec<MediaItem> },
    /// Le bilan des favoris et leurs groupes.
    #[serde(rename = "favoritesOverview")]
    FavoritesOverview {
        items: Vec<MediaItem>,
        #[ts(optional = nullable)]
        mode: Option<FavoritesGroupMode>,
    },
    /// Les quatre tuiles du bilan des favoris, croisées avec le type et le statut choisis.
    #[serde(rename = "favoritesTiles")]
    FavoritesTiles {
        items: Vec<MediaItem>,
        /// « all », « Movie » ou « Series ».
        kind: String,
        #[ts(optional = nullable)]
        status: Option<String>,
    },
    /// Ma liste : le bilan de la liste entière (`items`), les étapes de ce que
    /// les filtres retiennent (`filtered`), ce que l'étape choisie en garde, et
    /// la file « Reprendre » (`limit`, 12 par défaut).
    #[serde(rename = "watchlistOverview")]
    WatchlistOverview {
        items: Vec<MediaItem>,
        filtered: Vec<MediaItem>,
        /// « new », « inProgress », « watched » ; autre : toutes.
        #[ts(optional = nullable)]
        stage: Option<String>,
        #[ts(optional = nullable)]
        limit: Option<usize>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WatchlistOverview {
    pub summary: WatchlistSummary,
    pub stages: WatchlistSummary,
    pub visible: Vec<MediaItem>,
    pub resume: Vec<MediaItem>,
    /// Où en est chaque titre montré (visibles et « Reprendre »), une fois chacun.
    pub rows: Vec<WatchRow>,
}

/// Où en est un titre de Ma liste : son étape, la barre, ce qu'il reste.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WatchRow {
    pub id: String,
    pub stage: WatchStage,
    pub progress: Option<f64>,
    pub remaining: Option<RemainingInfo>,
}

fn rows_of(lists: [&[MediaItem]; 2]) -> Vec<WatchRow> {
    let mut rows: Vec<WatchRow> = Vec::new();
    for item in lists.into_iter().flatten() {
        if rows.iter().all(|row| row.id != item.id) {
            rows.push(WatchRow {
                id: item.id.clone(),
                stage: watch_stage(item),
                progress: watch_progress(item),
                remaining: watch_remaining(item),
            });
        }
    }
    rows
}

/// Un groupe de favoris et son titre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FavoritesGroupView {
    #[serde(flatten)]
    pub group: FavoritesGroup,
    pub label: FavoritesGroupLabel,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FavoritesOverview {
    pub summary: FavoritesSummary,
    pub groups: Vec<FavoritesGroupView>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum CollectionAnswer {
    #[serde(rename = "collectionFilter")]
    CollectionFilter(Vec<MediaItem>),
    #[serde(rename = "collectionGenres")]
    CollectionGenres(Vec<CollectionGenre>),
    #[serde(rename = "favoritesOverview")]
    FavoritesOverview(FavoritesOverview),
    #[serde(rename = "favoritesTiles")]
    FavoritesTiles(FavoritesTiles),
    #[serde(rename = "watchlistOverview")]
    WatchlistOverview(Box<WatchlistOverview>),
}

pub async fn handle(context: &CoreContext, intent: CollectionIntent) -> Result<CollectionAnswer, Refusal> {
    Ok(match intent {
        CollectionIntent::CollectionFilter { items, filter } => {
            CollectionAnswer::CollectionFilter(filter_collection(context, items, &filter).await?)
        }
        CollectionIntent::CollectionGenres { items } => {
            CollectionAnswer::CollectionGenres(collection_genres(context, &items).await?)
        }
        CollectionIntent::FavoritesOverview { items, mode } => {
            let groups = group_favorites(context, &items, mode.unwrap_or_default()).await?;
            CollectionAnswer::FavoritesOverview(FavoritesOverview {
                summary: summarize_favorites(&items),
                groups: groups
                    .into_iter()
                    .map(|group| FavoritesGroupView {
                        label: favorites_group_label(&group),
                        group,
                    })
                    .collect(),
            })
        }
        CollectionIntent::FavoritesTiles { items, kind, status } => {
            CollectionAnswer::FavoritesTiles(favorites_tiles(&items, &kind, status.as_deref()))
        }
        CollectionIntent::WatchlistOverview {
            items,
            filtered,
            stage,
            limit,
        } => {
            let resume = resume_queue(&items, limit.unwrap_or(12));
            let stages = summarize_watchlist(&filtered);
            let visible = filter_by_watch_stage(&filtered, parse_watch_stage_filter(stage.as_deref()));
            CollectionAnswer::WatchlistOverview(Box::new(WatchlistOverview {
                summary: summarize_watchlist(&items),
                stages,
                rows: rows_of([&visible, &resume]),
                visible,
                resume,
            }))
        }
    })
}
