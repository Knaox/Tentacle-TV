//! « AJOUTER À UNE PLAYLIST » : où — `usePlaylistChooserSections` et `chooserSections.ts`. Les playlists où ce compte peut
//! ajouter : ses FAVORITES d'abord, dans l'ordre personnel, puis les autres dans le leur.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::door::feature;
use crate::octave::lists::shelves::{ShelfItem, ShelfRef, arrange_shelf, shelf_key_of, shelf_playlist_key};
use crate::octave::net::MusicCall;
use crate::octave::rows;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctavePlaylistChooser")]
pub struct PlaylistChooser {
    /// `MusicPlaylist`, prêtes à dessiner.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub favorites: Vec<Value>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub others: Vec<Value>,
}

/// Les sections, d'après la liste du compte et ses rubriques. PUR.
pub fn sections(playlists: &[Value], shelves: Option<&Value>) -> PlaylistChooser {
    let allowed: HashMap<String, &Value> = playlists
        .iter()
        .filter(|playlist| playlist["canAdd"] == true)
        .map(|playlist| (shelf_key_of(playlist), playlist))
        .collect();
    let item = |playlist: &Value| ShelfItem {
        key: shelf_key_of(playlist),
        favorite: playlist["favorite"].as_bool(),
    };
    let listing: Vec<ShelfItem> = playlists.iter().map(item).collect();
    let served: Vec<ShelfItem> = shelves
        .and_then(|shelves| shelves["playlists"].as_array())
        .into_iter()
        .flatten()
        .map(|entry| ShelfItem {
            key: shelf_playlist_key(entry),
            // Une playlist d'extension n'est dans la rubrique que favorite.
            favorite: match entry["kind"].as_str() {
                Some("library") => entry["playlist"]["favorite"].as_bool(),
                _ => Some(true),
            },
        })
        .collect();
    let order: Vec<String> = shelves
        .and_then(|shelves| shelves["order"]["playlists"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|key| key.as_str().map(str::to_owned))
        .collect();
    let (favorites, rest) = if shelves.is_some() {
        let arranged = arrange_shelf(&served, &listing, &order, true);
        let key = |at: &ShelfRef| match at {
            ShelfRef::Listing(index) => listing[*index].key.clone(),
            ShelfRef::Favorites(index) => served[*index].key.clone(),
        };
        (
            arranged.favorites.iter().map(key).collect(),
            arranged.rest.iter().map(|index| listing[*index].key.clone()).collect(),
        )
    } else {
        (
            Vec::new(),
            listing.iter().map(|item| item.key.clone()).collect::<Vec<_>>(),
        )
    };
    let mut taken: HashSet<String> = HashSet::new();
    let mut pick = |keys: Vec<String>| -> Vec<Value> {
        keys.into_iter()
            .filter_map(|key| {
                let playlist = (*allowed.get(&key)?).clone();
                taken.insert(key).then_some(playlist)
            })
            .collect()
    };
    PlaylistChooser {
        favorites: pick(favorites),
        others: pick(rest),
    }
}

pub async fn playlist_chooser(context: &CoreContext) -> Result<PlaylistChooser, Refusal> {
    let playlists = rows::music_rows(context, MusicCall::Playlists).await?;
    let shelves = if feature(context, "octave.libraryFavorites") {
        rows::music_rows(context, MusicCall::Shelves).await.ok()
    } else {
        None
    };
    Ok(sections(
        playlists.as_array().map(Vec::as_slice).unwrap_or_default(),
        shelves.as_ref(),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn playlist(id: &str, can_add: bool, favorite: bool) -> Value {
        json!({ "jellyfinId": id, "name": id, "canAdd": can_add, "favorite": favorite })
    }

    fn ids(list: &[Value]) -> Vec<&str> {
        list.iter()
            .filter_map(|playlist| playlist["jellyfinId"].as_str())
            .collect()
    }

    #[test]
    fn the_favorites_first_each_in_the_order_of_the_account_and_only_where_one_can_add() {
        let playlists = [
            playlist("a", true, false),
            playlist("b", true, true),
            playlist("c", false, true),
            playlist("d", true, true),
            playlist("e", true, false),
        ];
        let shelves = json!({
            "playlists": [{ "kind": "library", "playlist": playlist("b", true, true) },
                { "kind": "external", "playlist": { "external": { "pluginId": "demo", "id": "x" } } }],
            "order": { "playlists": ["jf:d", "jf:b", "jf:e", "jf:a"] },
        });
        let told = sections(&playlists, Some(&shelves));
        assert_eq!(ids(&told.favorites), ["d", "b"]);
        assert_eq!(ids(&told.others), ["e", "a"]);
        // Un serveur qui ne garde pas de favoris : une seule liste, telle qu'elle vient.
        let plain = sections(&playlists, None);
        assert!(plain.favorites.is_empty());
        assert_eq!(ids(&plain.others), ["a", "b", "d", "e"]);
    }
}
