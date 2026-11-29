//! LE FOND DE LA BANNIÈRE d'une bibliothèque — `useRandomLibraryBackdrop` et `libraryBannerItem`
//! du web : un titre TIRÉ AU SORT parmi ceux qui ont un fond (Jellyfin tire : `SortBy=Random`,
//! `HasBackdrop=true`, `Limit=1`), sinon le premier des « Derniers ajouts » qui en a un (un épisode
//! prend celui de sa série). Aucun : pas de fond — jamais une affiche agrandie à sa place. Le
//! fond ne suit PAS les filtres de la grille (l'écran garde le tirage).

use super::fetch::Remote;
use super::home;
use crate::jellyfin::JellyfinError;
use crate::jellyfin::models::MediaItem;

/// `resolveBackdropId` : le titre a-t-il un fond à lui, ou celui de son parent ?
pub fn has_backdrop(item: &MediaItem) -> bool {
    let own = item.backdrop_image_tags.as_ref().is_some_and(|tags| !tags.is_empty());
    let parent = item
        .parent_backdrop_image_tags
        .as_ref()
        .is_some_and(|tags| !tags.is_empty());
    own || parent
}

/// Le titre de la bannière d'une bibliothèque ; `None` : rien qui ait un fond.
pub async fn banner_item(remote: &Remote, library_id: &str) -> Result<Option<MediaItem>, JellyfinError> {
    let drawn = remote
        .items(
            &remote.user_path("Items"),
            &[
                ("ParentId", library_id),
                ("IncludeItemTypes", "Movie,Series"),
                ("Recursive", "true"),
                ("ExcludeLocationTypes", "Virtual"),
                ("IsMissing", "false"),
                ("HasBackdrop", "true"),
                ("SortBy", "Random"),
                ("Limit", "1"),
                ("Fields", home::FIELDS),
                ("EnableImageTypes", "Primary,Backdrop,Logo,Thumb"),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await?;
    if let Some(item) = drawn.into_iter().find(has_backdrop) {
        return Ok(Some(item));
    }
    let latest: Vec<MediaItem> = remote
        .get(
            &remote.user_path("Items/Latest"),
            &[
                ("ParentId", library_id),
                ("Limit", "16"),
                ("Fields", home::FIELDS),
                ("EnableImageTypes", "Primary,Backdrop,Logo,Thumb"),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
        .unwrap_or_default();
    Ok(latest.into_iter().find(has_backdrop))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("un titre")
    }

    #[test]
    fn a_title_has_a_backdrop_of_its_own_or_its_parents_never_a_poster() {
        assert!(has_backdrop(&item(json!({ "Id": "m", "BackdropImageTags": ["t"] }))));
        assert!(has_backdrop(&item(
            json!({ "Id": "e", "Type": "Episode", "ParentBackdropImageTags": ["t"] })
        )));
        assert!(!has_backdrop(&item(
            json!({ "Id": "s", "ImageTags": { "Primary": "p" } })
        )));
        assert!(!has_backdrop(&item(json!({ "Id": "x", "BackdropImageTags": [] }))));
    }
}
