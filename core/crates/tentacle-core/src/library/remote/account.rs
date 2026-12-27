//! LES DONNÉES DU COMPTE, lues et ÉCRITES chez Jellyfin avec le jeton du
//! compte : favori, vu, Ma liste (`UserData.Likes`, comme aujourd'hui — un
//! compte qui passe du serveur au direct retrouve sa liste). Requêtes de
//! `packages/api-client/src/hooks/useFavorite.ts`, `useWatchedToggle.ts`,
//! `useWatchlist.ts` et `useSeriesListMembership.ts`.
//!
//! La note personnelle n'est PAS ici : elle vit sur le serveur Tentacle
//! (`/api/ratings`) et n'existe pas en direct (`library.personalRating`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::fetch::Remote;
use super::home::{FIELDS, IMAGE_TYPES};
use crate::jellyfin::models::{MediaItem, UserItemData};
use crate::jellyfin::{JellyfinError, JellyfinRequest};

/// Une donnée du compte qui se bascule sur un titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum UserDataToggle {
    Favorite,
    /// « Vu ».
    Played,
    /// Ma liste.
    Watchlist,
}

/// Pose ou retire une donnée du compte sur un titre ; rend ce que Jellyfin
/// dit alors du titre (`UserItemDataDto`), s'il le dit.
pub async fn set_user_data(
    remote: &Remote,
    toggle: UserDataToggle,
    item_id: &str,
    on: bool,
) -> Result<Option<UserItemData>, JellyfinError> {
    let path = remote.user_path(&match toggle {
        UserDataToggle::Favorite => format!("FavoriteItems/{item_id}"),
        UserDataToggle::Played => format!("PlayedItems/{item_id}"),
        UserDataToggle::Watchlist => format!("Items/{item_id}/Rating"),
    });
    let request = match (on, toggle) {
        (true, UserDataToggle::Watchlist) => JellyfinRequest::post(path).query("likes", "true"),
        (true, _) => JellyfinRequest::post(path),
        (false, _) => JellyfinRequest::delete(path),
    };
    let response = remote.jellyfin.send(request).await?;
    Ok(response.json())
}

/// Ce qu'un geste change d'un titre, tout de suite (avant la réponse de Jellyfin).
pub fn toggle_patch(toggle: UserDataToggle, on: bool) -> UserItemData {
    match toggle {
        UserDataToggle::Favorite => UserItemData {
            is_favorite: Some(on),
            ..UserItemData::default()
        },
        UserDataToggle::Played => UserItemData {
            played: Some(on),
            played_percentage: Some(if on { 100.0 } else { 0.0 }),
            ..UserItemData::default()
        },
        UserDataToggle::Watchlist => UserItemData {
            likes: Some(on),
            ..UserItemData::default()
        },
    }
}

/// Une liste du compte : Ma liste (`Likes`) ou ses favoris (`IsFavorite`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum UserList {
    Watchlist,
    Favorites,
}

impl UserList {
    fn filter(self) -> &'static str {
        match self {
            Self::Watchlist => "Likes",
            Self::Favorites => "IsFavorite",
        }
    }
}

/// Les films et les séries d'une liste, du plus récent au plus ancien : les
/// vingt premiers (la rangée de l'accueil), ou TOUS (la page de la liste).
pub async fn user_list(remote: &Remote, list: UserList, all: bool) -> Result<Vec<MediaItem>, JellyfinError> {
    let fields = if all {
        // Leur date d'arrivée : un titre à la demande se range parmi eux (`library::absent::merge`).
        format!("{FIELDS},Studios,DateCreated")
    } else {
        FIELDS.to_owned()
    };
    let mut query = vec![
        ("Filters", list.filter()),
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Series"),
        ("SortBy", "DateCreated"),
        ("SortOrder", "Descending"),
    ];
    if !all {
        query.push(("Limit", "20"));
    }
    query.extend([
        ("Fields", fields.as_str()),
        ("EnableImageTypes", IMAGE_TYPES),
        ("ImageTypeLimit", "1"),
        ("EnableUserData", "true"),
    ]);
    remote.items(&remote.user_path("Items"), &query).await
}

/// Combien de films et de séries dans une liste, sans en lire un seul.
pub async fn user_list_count(remote: &Remote, list: UserList) -> Result<u32, JellyfinError> {
    let query = [
        ("Filters", list.filter()),
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Series"),
        ("Limit", "0"),
        ("EnableTotalRecordCount", "true"),
    ];
    let page = remote.page(&remote.user_path("Items"), &query).await?;
    Ok(u32::try_from(page.total).unwrap_or(0))
}

/// Les SÉRIES d'une liste, par leur identifiant : c'est à leur niveau que Ma
/// liste et le favori d'un épisode se lisent.
pub async fn series_ids(remote: &Remote, list: UserList) -> Result<Vec<String>, JellyfinError> {
    let items = remote
        .items(
            &remote.user_path("Items"),
            &[
                ("Filters", list.filter()),
                ("Recursive", "true"),
                ("IncludeItemTypes", "Series"),
                ("EnableUserData", "false"),
            ],
        )
        .await?;
    Ok(items
        .into_iter()
        .map(|item| item.id)
        .filter(|id| !id.is_empty())
        .collect())
}

/// Le titre que le favori et Ma liste visent : la SÉRIE d'un épisode, sinon
/// le titre lui-même (`seriesStateId`, `useFavoriteForItem`).
pub fn list_target_id(item: &MediaItem) -> &str {
    match (item.r#type.as_str(), item.series_id.as_deref()) {
        ("Episode", Some(series_id)) if !series_id.is_empty() => series_id,
        _ => &item.id,
    }
}
