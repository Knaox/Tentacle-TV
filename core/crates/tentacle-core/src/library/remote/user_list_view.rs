//! MA LISTE ou MES FAVORIS, tels que la page les montre — ce que l'ancien web
//! faisait en mémoire (`useCollectionFilters` → `filterCollection`, les genres
//! proposés, les tuiles du bilan, les étapes et la file « Reprendre » de Ma
//! liste) : la liste ENTIÈRE lue, filtrée et triée d'après l'état de la barre
//! (le même que celui d'une bibliothèque), l'onglet de type et l'étape, puis
//! habillée en cartes.
//!
//! Le filtre par plateforme (TMDB) s'applique APRÈS le reste, comme en bibliothèque
//! (`usePlatformFilter`). La pilule « Favoris » de Ma liste ne garde que les titres aussi mis en
//! favori — l'ancien web la montrait sans l'appliquer (`filterCollection` l'ignore) : écart voulu.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::account::{UserList, user_list};
use super::card_model::{CardModel, CardOptions};
use super::cards::build_cards;
use super::fetch::Remote;
use super::platform_filter::{PlatformOption, filter_by_platforms, platform_options};
use super::user_list_groups::{UserListGroup, user_list_groups};
use super::watchlist_upkeep::{WatchlistView, watchlist_view};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::account::watchlist::{
    WatchStage, WatchlistRowFacts, WatchlistSummary, filter_by_watch_stage, resume_queue, summarize_watchlist,
    watchlist_row_facts,
};
use crate::library::catalog::browse::BrowseState;
use crate::library::collection::favorites::{FavoritesGroupMode, summarize_favorites};
use crate::library::collection::filter::{
    CollectionFilterInput, CollectionGenre, collection_genres, filter_collection,
};
use crate::library::collection::tiles::{FavoritesTiles, favorites_tiles};

/// La file « Reprendre » de Ma liste : douze titres au plus.
const RESUME_LIMIT: usize = 12;

/// Ce que la page demande en plus de la barre : l'onglet de type (`all`, `Movie`, `Series`),
/// l'étape de Ma liste, le regroupement de Mes favoris.
pub struct UserListShape<'a> {
    pub kind: &'a str,
    pub stage: Option<WatchStage>,
    pub group: FavoritesGroupMode,
}

/// La page d'une liste.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserListPage {
    /// Les titres retenus, dans l'ordre du tri, en cartes.
    pub cards: Vec<CardModel>,
    /// Les titres de la liste entière (avant filtre).
    pub total: usize,
    /// Les genres proposés, ceux des titres de la liste.
    pub genres: Vec<CollectionGenre>,
    /// Les tuiles du bilan (Mes favoris), croisées avec le type et le statut choisis.
    pub tiles: FavoritesTiles,
    /// Les étapes de la liste entière (« 29 titres · 8 en cours · 5 terminés »).
    pub summary: WatchlistSummary,
    /// Les étapes de ce que la barre retient, avant le filtre d'étape (les compteurs du segment).
    pub stages: WatchlistSummary,
    /// « Reprendre » (Ma liste) : les titres commencés, le dernier regardé en tête.
    pub resume: Vec<CardModel>,
    /// Les plateformes du menu « Plateformes ».
    #[serde(default)]
    pub platforms: Vec<PlatformOption>,
    /// Ma liste : la ligne de la vue LISTE de chaque carte, dans le même ordre ; vide pour Mes favoris.
    #[serde(default)]
    pub rows: Vec<WatchlistRowFacts>,
    /// Mes favoris regroupés (« Regrouper ») : les mêmes cartes, rangées ; vide sous « Aucun ».
    #[serde(default)]
    pub groups: Vec<UserListGroup>,
    /// La durée cumulée des films de la liste entière, en minutes (« · 12 h de films »).
    #[serde(default)]
    pub movie_minutes: f64,
}

/// La pilule « Favoris » : seulement les titres mis en favori.
pub fn keep_favorites(
    items: Vec<crate::jellyfin::models::MediaItem>,
    on: bool,
) -> Vec<crate::jellyfin::models::MediaItem> {
    if !on {
        return items;
    }
    items
        .into_iter()
        .filter(|item| item.user_data.as_ref().and_then(|data| data.is_favorite) == Some(true))
        .collect()
}

/// Le filtre d'une collection d'après l'état de la barre : les genres d'une
/// collection sont des NOMS (`collectionGenres` les propose ainsi).
pub fn collection_filter_of(state: &BrowseState, kind: &str) -> CollectionFilterInput {
    let year = |value: Option<i64>| value.and_then(|year| i32::try_from(year).ok());
    CollectionFilterInput {
        search: state.search.clone(),
        r#type: kind.to_owned(),
        genres: state.genre_ids.clone(),
        year_from: year(state.year_from),
        year_to: year(state.year_to),
        rating_min: state.rating_min,
        status_filter: state.status_filter.clone(),
        sort_by: state.sort_by.clone(),
        sort_order: state.sort_order.clone(),
    }
}

pub async fn user_list_page(
    context: &CoreContext,
    remote: &Remote,
    list: UserList,
    state: &BrowseState,
    shape: UserListShape<'_>,
    options: CardOptions,
) -> Result<UserListPage, Refusal> {
    let UserListShape { kind, stage, group } = shape;
    let items = user_list(remote, list, true).await?;
    // Ma liste (D-50) : ce qui est vu n'y est plus ; l'épisode qui reste d'une série la remplace
    // à l'affichage, la série gardant sa place pour filtrer et trier.
    let view = match list {
        UserList::Watchlist => watchlist_view(context, remote, items).await,
        UserList::Favorites => WatchlistView {
            items,
            ..WatchlistView::default()
        },
    };
    let items = view.items.clone();
    let total = items.len();
    let genres = collection_genres(context, &items).await?;
    let tiles = favorites_tiles(&items, kind, state.status_filter.as_deref());
    let summary = summarize_watchlist(&items);
    let movie_minutes = summarize_favorites(&items).movie_minutes;
    let resume = match list {
        UserList::Watchlist => resume_queue(&items, RESUME_LIMIT),
        UserList::Favorites => Vec::new(),
    };
    let kept = filter_collection(context, items, &collection_filter_of(state, kind)).await?;
    let kept = keep_favorites(kept, state.is_favorite && list == UserList::Watchlist);
    let kept = filter_by_platforms(context, kept, &state.platform_ids).await;
    let stages = summarize_watchlist(&kept);
    let shown = view.shown(filter_by_watch_stage(&kept, stage));
    let rows: Vec<WatchlistRowFacts> = match list {
        UserList::Watchlist => shown.iter().map(watchlist_row_facts).collect(),
        UserList::Favorites => Vec::new(),
    };
    let resume = match resume.is_empty() {
        true => Vec::new(),
        false => build_cards(context, remote, view.shown(resume), options).await,
    };
    let group = if list == UserList::Favorites {
        group
    } else {
        FavoritesGroupMode::None
    };
    let cards = build_cards(context, remote, shown.clone(), options).await;
    let groups = user_list_groups(context, &shown, &cards, group).await?;
    Ok(UserListPage {
        cards,
        total,
        genres,
        tiles,
        summary,
        stages,
        resume,
        platforms: platform_options(),
        rows,
        groups,
        movie_minutes,
    })
}
