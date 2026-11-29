//! Les DONNÉES D'UTILISATEUR d'un titre (`UserItemDataDto`) et une
//! BIBLIOTHÈQUE (`/UserViews`) — `UserItemData` et `LibraryView` de
//! `packages/shared/src/types/media.ts`.

use std::collections::BTreeMap;

use super::lenient::jellyfin_model;

jellyfin_model! {
    /// Ce que le compte a fait d'un titre.
    pub struct UserItemData {
        #[ts(type = "number")]
        "PlaybackPositionTicks" => playback_position_ticks: i64,
        "PlayCount" => play_count: i32,
        "IsFavorite" => is_favorite: bool,
        "Played" => played: bool,
        /// « Ma liste » sur un serveur Tentacle ; `null` côté Jellyfin vaut absent.
        "Likes" => likes: bool,
        "PlayedPercentage" => played_percentage: f64,
        "UnplayedItemCount" => unplayed_item_count: i32,
        "LastPlayedDate" => last_played_date: String,
    }
}

jellyfin_model! {
    /// Une bibliothèque du compte, telle que `/UserViews` la rend.
    pub struct LibraryView {
        always {
            "Id" => id: String,
            "Name" => name: String,
        }
        "CollectionType" => collection_type: String,
        "ImageTags" => image_tags: BTreeMap<String, String>,
        "BackdropImageTags" => backdrop_image_tags: Vec<String>,
        "ChildCount" => child_count: i32,
        "RecursiveItemCount" => recursive_item_count: i32,
    }
}
