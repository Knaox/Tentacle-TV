//! Ce que la porte rend des bibliothèques, de la fiche et des données du
//! compte LUES ET ÉCRITES CHEZ JELLYFIN (`library.*`), dans les deux modes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::account::{UserDataToggle, UserList, series_ids, set_user_data, toggle_patch, user_list};
use super::cards::{forget_lists, hold_pending, release_pending};
use super::detail::{self, EpisodeDetail};
use super::fetch::Remote;
use super::languages::{LibraryLanguages, library_languages};
use super::libraries::{self, LibraryEntry, LibraryFacet, LibraryGroupRow};
use super::search::search_items;
use super::watchlist_upkeep::{on_added, spawn_after_watched, watchlist_shown};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::jellyfin::models::{MediaItem, UserItemData};
use crate::library::LibraryEvent;
use crate::library::catalog::query::{CatalogFilters, CatalogPage};
use crate::library::detail::door::SeriesWatchState;
use crate::library::detail::watch_state::{
    SeriesPlayPill, get_next_episode_label, series_play_pill, series_play_target,
};
use crate::library::groups::library_groups::LibraryGroupContext;
use crate::library::groups::model::GroupMode;

type Filters = Box<CatalogFilters>;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RemoteDataIntent {
    /// Les bibliothèques du compte, leurs comptes et cinq titres au hasard.
    #[serde(rename = "libraries")]
    Libraries {},
    /// Une page du catalogue d'une bibliothèque.
    #[serde(rename = "libraryPage")]
    LibraryPage {
        library_id: String,
        #[serde(default)]
        filters: Filters,
        #[ts(optional = nullable, type = "number")]
        page_start: Option<i64>,
    },
    /// Le nombre de titres de chaque filtre (`null` : pas de réponse).
    #[serde(rename = "libraryCounts")]
    LibraryCounts {
        library_id: String,
        filters: Vec<CatalogFilters>,
    },
    /// Les rangées d'une bibliothèque rangée par groupes ; `null` : un compte manque.
    #[serde(rename = "libraryGroupRows")]
    LibraryGroupRows {
        library_id: String,
        mode: GroupMode,
        context: LibraryGroupContext,
        #[serde(default)]
        base: Filters,
    },
    #[serde(rename = "libraryGenres")]
    LibraryGenres { library_id: String },
    #[serde(rename = "libraryStudios")]
    LibraryStudios { library_id: String },
    /// Les langues filtrables d'une bibliothèque ; `null` : ce Jellyfin ne sait pas filtrer.
    #[serde(rename = "libraryLanguages")]
    LibraryLanguages { library_id: String },
    /// La fiche d'un titre.
    #[serde(rename = "item")]
    Item { item_id: String },
    #[serde(rename = "seasons")]
    Seasons { series_id: String },
    /// Les épisodes d'une saison : `lite` (défaut), `sources` ou `full`.
    #[serde(rename = "seasonEpisodes")]
    SeasonEpisodes {
        series_id: String,
        season_id: String,
        #[ts(optional = nullable)]
        detail: Option<EpisodeDetail>,
    },
    #[serde(rename = "seriesEpisodes")]
    SeriesEpisodes { series_id: String },
    /// L'épisode à lancer d'une série.
    #[serde(rename = "seriesWatch")]
    SeriesWatch { series_id: String },
    /// Les titres proches d'un titre.
    #[serde(rename = "similar")]
    Similar {
        item_id: String,
        #[ts(optional = nullable)]
        parent_id: Option<String>,
    },
    #[serde(rename = "collectionItems")]
    CollectionItems { box_set_id: String },
    /// « Fait partie de » : les collections qui contiennent ce titre (Jellyfin 12.0+ ; avant : aucune).
    #[serde(rename = "includedIn")]
    IncludedIn { item_id: String },
    /// Les films et les séries qui répondent à une saisie (Jellyfin cherche ;
    /// repli sur le mot le plus long, reclassé sur la saisie complète).
    #[serde(rename = "searchItems")]
    SearchItems { query: String },
    /// Pose ou retire un favori, un « vu », un titre de Ma liste.
    #[serde(rename = "setUserData")]
    SetUserData {
        toggle: UserDataToggle,
        item_id: String,
        on: bool,
    },
    /// Ma liste ou les favoris : les vingt premiers, ou tous (`all`).
    #[serde(rename = "userList")]
    UserList {
        list: UserList,
        #[ts(optional = nullable)]
        all: Option<bool>,
    },
    /// Les séries de Ma liste ou des favoris, par leur identifiant.
    #[serde(rename = "userListSeriesIds")]
    UserListSeriesIds { list: UserList },
}

/// Ce que Jellyfin dit du titre après une écriture (`null` : il ne l'a pas dit).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserDataWritten {
    pub user_data: Option<UserItemData>,
}

type Items = Vec<MediaItem>;

/// L'état de visionnage d'une série pour la FICHE : celui de la règle partagée, plus ce que dit
/// sa pilule de lecture (`DetailPlayButton`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeriesWatchView {
    #[serde(flatten)]
    pub state: SeriesWatchState,
    pub pill: SeriesPlayPill,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum RemoteDataAnswer {
    #[serde(rename = "libraries")]
    Libraries(Vec<LibraryEntry>),
    #[serde(rename = "libraryPage")]
    LibraryPage(CatalogPage),
    #[serde(rename = "libraryCounts")]
    LibraryCounts(Vec<Option<u32>>),
    #[serde(rename = "libraryGroupRows")]
    LibraryGroupRows(Option<Vec<LibraryGroupRow>>),
    #[serde(rename = "libraryGenres")]
    LibraryGenres(Vec<LibraryFacet>),
    #[serde(rename = "libraryStudios")]
    LibraryStudios(Vec<LibraryFacet>),
    #[serde(rename = "libraryLanguages")]
    LibraryLanguages(Option<LibraryLanguages>),
    #[serde(rename = "item")]
    Item(Box<MediaItem>),
    #[serde(rename = "seasons")]
    Seasons(Items),
    #[serde(rename = "seasonEpisodes")]
    SeasonEpisodes(Items),
    #[serde(rename = "seriesEpisodes")]
    SeriesEpisodes(Items),
    #[serde(rename = "seriesWatch")]
    SeriesWatch(SeriesWatchView),
    #[serde(rename = "similar")]
    Similar(Items),
    #[serde(rename = "collectionItems")]
    CollectionItems(Items),
    #[serde(rename = "includedIn")]
    IncludedIn(Items),
    #[serde(rename = "searchItems")]
    SearchItems(Items),
    #[serde(rename = "setUserData")]
    SetUserData(UserDataWritten),
    #[serde(rename = "userList")]
    UserList(Items),
    #[serde(rename = "userListSeriesIds")]
    UserListSeriesIds(Vec<String>),
}

pub async fn handle(context: &CoreContext, intent: RemoteDataIntent) -> Result<RemoteDataAnswer, Refusal> {
    use RemoteDataAnswer as A;
    use RemoteDataIntent as I;
    let remote = Remote::open(context)?;
    let r = &remote;
    Ok(match intent {
        I::Libraries {} => A::Libraries(libraries::libraries(r).await?),
        I::LibraryPage {
            library_id,
            filters,
            page_start,
        } => A::LibraryPage(libraries::catalog(r, &library_id, &filters, page_start).await?),
        I::LibraryCounts { library_id, filters } => A::LibraryCounts(libraries::counts(r, &library_id, &filters).await),
        I::LibraryGroupRows {
            library_id,
            mode,
            context,
            base,
        } => A::LibraryGroupRows(libraries::groups(r, &library_id, mode, &context, &base).await),
        I::LibraryGenres { library_id } => A::LibraryGenres(libraries::genres(r, &library_id).await?),
        I::LibraryStudios { library_id } => A::LibraryStudios(libraries::studios(r, &library_id).await?),
        I::LibraryLanguages { library_id } => A::LibraryLanguages(library_languages(r, &library_id).await?),
        I::Item { item_id } => A::Item(Box::new(detail::item(r, &item_id).await?)),
        I::Seasons { series_id } => A::Seasons(detail::seasons(r, &series_id).await?),
        I::SeasonEpisodes {
            series_id,
            season_id,
            detail,
        } => A::SeasonEpisodes(detail::season_episodes(r, &series_id, &season_id, detail.unwrap_or_default()).await?),
        I::SeriesEpisodes { series_id } => A::SeriesEpisodes(detail::series_episodes(r, &series_id).await?),
        I::SeriesWatch { series_id } => {
            let next = detail::series_watch_state(r, &series_id).await?;
            A::SeriesWatch(SeriesWatchView {
                pill: series_play_pill(&next),
                state: SeriesWatchState {
                    target: series_play_target(Some(&next)),
                    label: get_next_episode_label(&next),
                    next,
                },
            })
        }
        I::Similar { item_id, parent_id } => A::Similar(detail::similar(r, &item_id, parent_id.as_deref()).await?),
        I::CollectionItems { box_set_id } => A::CollectionItems(detail::collection_items(r, &box_set_id).await?),
        I::IncludedIn { item_id } => A::IncludedIn(detail::included_in(r, &item_id).await?),
        I::SearchItems { query } => A::SearchItems(search_items(r, &query).await?),
        I::SetUserData { toggle, item_id, on } => A::SetUserData(UserDataWritten {
            user_data: write_user_data(context, r, toggle, &item_id, on).await?,
        }),
        I::UserList { list, all } => A::UserList(match list {
            UserList::Watchlist => watchlist_shown(context, r, all == Some(true)).await?,
            UserList::Favorites => user_list(r, list, all == Some(true)).await?,
        }),
        I::UserListSeriesIds { list } => A::UserListSeriesIds(series_ids(r, list).await?),
    })
}

/// Une écriture du compte, avec son état EN VOL : le geste se voit tout de
/// suite sur les cartes (et les clients l'apprennent), puis Jellyfin tranche —
/// il confirme, ou le geste est défait.
async fn write_user_data(
    context: &CoreContext,
    remote: &Remote,
    toggle: UserDataToggle,
    item_id: &str,
    on: bool,
) -> Result<Option<UserItemData>, Refusal> {
    let patch = toggle_patch(toggle, on);
    let token = hold_pending(context, item_id, patch.clone());
    let tell = |user_data: Option<UserItemData>, pending: bool, failed: bool| {
        context.events.emit(&Event::Library(LibraryEvent::UserData {
            item_id: item_id.to_owned(),
            user_data,
            pending,
            failed,
        }));
    };
    tell(Some(patch.clone()), true, false);
    let written = set_user_data(remote, toggle, item_id, on).await;
    release_pending(context, token);
    // Ma liste et les favoris se lisent au niveau des séries : à relire.
    forget_lists(context);
    match written {
        Ok(user_data) => {
            // Ma liste (D-50) : un titre déjà vu qu'on y ajoute repart de zéro, AVANT que les
            // rangées ne la relisent ; un « vu » posé en fait sortir ce qu'il achève.
            match (toggle, on) {
                (UserDataToggle::Watchlist, true) => on_added(context, remote, item_id).await,
                (UserDataToggle::Played, true) => spawn_after_watched(context, item_id),
                _ => {}
            }
            tell(Some(user_data.clone().unwrap_or(patch)), false, false);
            // « Reprendre », « Prochains épisodes », Ma liste… : leur appartenance a changé.
            crate::library::live::gesture::tell_gesture(context, &remote.user_id, toggle);
            Ok(user_data)
        }
        Err(error) => {
            tell(None, false, true);
            Err(error.into())
        }
    }
}
