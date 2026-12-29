//! LE FAVORI d'un album, d'un artiste, d'une playlist, et LE MENU d'une collection — `useMusicShelves.ts`,
//! `useCollectionMenu.ts`. Le cœur se voit au toucher sur toutes les cartes (`octave.favoritesChanged` pour ce qui est de la
//! bibliothèque, `octave.heartChanged` pour tout), un refus le défait ; la rubrique, elle, se relit.
//!
//! Hors bibliothèque, le serveur garde un instantané de l'élément : sa carte, sans ses titres.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::octave::door::{FavoriteChange, OctaveEvent, PlaylistSharingTold, feature, sharing_known};
use crate::octave::keys::is_valid_external_ref;
use crate::octave::lists::people::PLAYLIST_FIELDS;
use crate::octave::lists::shelves::{shelf_key_of, shelf_playlist_key};
use crate::octave::net::{self, MusicCall};
use crate::octave::pages::collection_actions::{
    CollectionAction, CollectionActionContext, NewTracksPlace, PlaylistRights, collection_actions,
};
use crate::octave::rows::{self, DRESSED};

/// Ce qu'une rubrique garde de lourd et d'inutile à une carte.
const HEAVY: [&str; 6] = ["tracks", "description", "topTracks", "albums", "libraryAlbumId", "menu"];

/// Un élément d'une rubrique : « albums », « artists », « playlists ».
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveShelfSubject")]
pub struct ShelfSubject {
    pub section: String,
    /// `MusicAlbum`, `MusicArtist`, ou `MusicShelfPlaylist` (`{ kind, playlist }`).
    #[ts(type = "Record<string, unknown>")]
    pub item: Value,
}

impl ShelfSubject {
    /// L'élément lui-même : une playlist est rangée avec son origine.
    fn thing(&self) -> &Value {
        if self.section == "playlists" {
            &self.item["playlist"]
        } else {
            &self.item
        }
    }

    /// Sa clé dans sa rubrique (`shelfSubjectKey`).
    pub fn key(&self) -> String {
        if self.section == "playlists" {
            shelf_playlist_key(&self.item)
        } else {
            shelf_key_of(&self.item)
        }
    }

    fn library_id(&self) -> Option<&str> {
        self.thing()["jellyfinId"].as_str().filter(|id| !id.is_empty())
    }

    /// La référence chez son extension, si elle le désigne (`isValidExternalRef`).
    fn outside(&self) -> Option<&Value> {
        let external = &self.thing()["external"];
        let part = |name: &str| external[name].as_str();
        is_valid_external_ref(part("pluginId")?, part("id")?).then_some(external)
    }

    /// Le corps d'un geste ; `None` : le serveur n'aurait rien à garder.
    fn request(&self, favorite: bool) -> Option<Value> {
        if let Some(id) = self.library_id() {
            return Some(json!({ "section": self.section, "jellyfinId": id, "favorite": favorite }));
        }
        let name = match self.section.as_str() {
            "albums" => "album",
            "artists" => "artist",
            _ => "playlist",
        };
        let mut card = self.thing().as_object()?.clone();
        card.retain(|field, _| {
            !HEAVY.contains(&field.as_str())
                && !DRESSED.contains(&field.as_str())
                && !PLAYLIST_FIELDS.contains(&field.as_str())
        });
        let mut body = Map::from_iter([
            ("section".to_owned(), json!(self.section)),
            ("external".to_owned(), self.outside()?.clone()),
            ("favorite".to_owned(), json!(favorite)),
        ]);
        body.insert(name.to_owned(), Value::Object(card));
        Some(Value::Object(body))
    }
}

fn show(context: &CoreContext, subject: &ShelfSubject, on: bool) {
    if let Some(id) = subject.library_id() {
        let changes = vec![FavoriteChange {
            jellyfin_id: id.to_owned(),
            favorite: on,
        }];
        context
            .events
            .emit(&Event::Octave(OctaveEvent::FavoritesChanged { changes }));
    }
    let key = subject.key();
    context
        .events
        .emit(&Event::Octave(OctaveEvent::HeartChanged { key, on }));
}

/// Pose ou retire le favori. Un refus rend le cœur d'avant.
pub async fn shelf_toggle(context: &CoreContext, subject: &ShelfSubject, favorite: bool) -> Result<bool, Refusal> {
    let request = subject.request(favorite).ok_or(Refusal("octave_invalid_input"))?;
    show(context, subject, favorite);
    match net::run(context, MusicCall::ShelfFavorite { request }).await {
        Ok(_) => Ok(favorite),
        Err(refusal) => {
            show(context, subject, !favorite);
            Err(refusal)
        }
    }
}

/// Ce que la page sait de la place de l'élément dans sa rubrique ; ailleurs que dans la bibliothèque : rien.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/", rename = "OctaveShelfPlace")]
pub struct ShelfPlace {
    /// Montré dans une section ORDONNÉE.
    pub ordered: bool,
    pub at_top: bool,
    pub can_reorder: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveCollectionMenu")]
pub struct CollectionMenu {
    pub key: String,
    /// `null` : ce favori n'a pas de sens ici (serveur d'avant, élément que rien ne désigne).
    pub favorite: Option<bool>,
    /// Les actions, par groupes : un trait entre deux.
    pub groups: Vec<Vec<CollectionAction>>,
}

/// Le cœur de cet élément : son drapeau, sinon sa présence parmi les favoris du compte.
async fn favorite_of(context: &CoreContext, subject: &ShelfSubject) -> Option<bool> {
    let keepable = subject.library_id().is_some() || subject.outside().is_some();
    if !keepable || !feature(context, "octave.libraryFavorites") {
        return None;
    }
    if let Some(flag) = subject.thing()["favorite"].as_bool() {
        return Some(flag);
    }
    let key = subject.key();
    let shelves = rows::music_rows(context, MusicCall::Shelves)
        .await
        .unwrap_or(Value::Null);
    let listed = shelves[&subject.section].as_array().is_some_and(|list| {
        list.iter().any(|item| {
            key == if subject.section == "playlists" {
                shelf_playlist_key(item)
            } else {
                shelf_key_of(item)
            }
        })
    });
    Some(listed)
}

pub async fn collection_menu(context: &CoreContext, subject: &ShelfSubject, place: ShelfPlace) -> CollectionMenu {
    let favorite = favorite_of(context, subject).await;
    let playlist = subject.thing();
    let kind = match subject.section.as_str() {
        "albums" => "album",
        "artists" => "artist",
        _ => "playlist",
    };
    let editable = playlist["editable"] == true;
    let member = playlist["isMember"] == true;
    let sharing = if kind == "playlist" && editable {
        sharing_known(context).await
    } else {
        PlaylistSharingTold::default()
    };
    let new_tracks = (editable && feature(context, "octave.newTracksPlace")).then(|| {
        if playlist["newTracks"] == "bottom" {
            NewTracksPlace::Bottom
        } else {
            NewTracksPlace::Top
        }
    });
    let actions = collection_actions(&CollectionActionContext {
        kind: kind.to_owned(),
        favorite,
        can_favorite: favorite.is_some(),
        ordered: place.ordered,
        at_top: !place.ordered || place.at_top,
        can_reorder: place.can_reorder,
        playlist: (kind == "playlist").then_some(PlaylistRights {
            editable,
            is_member: member,
            can_share_with: sharing.members,
            can_share_link: sharing.share_link,
            new_tracks,
        }),
    });
    let mut groups: Vec<Vec<CollectionAction>> = Vec::new();
    for action in actions {
        match groups.last_mut() {
            Some(group) if group[0].group == action.group => group.push(action),
            _ => groups.push(vec![action]),
        }
    }
    CollectionMenu {
        key: subject.key(),
        favorite,
        groups,
    }
}

/// Un appui maintenu ouvre-t-il quelque chose (`hasCollectionActions`) ? Un album ou un artiste que la bibliothèque n'a pas
/// n'a rien à offrir ; un serveur qui ne garde pas les favoris n'offre que les gestes d'une playlist à soi, ou reçue. PUR.
pub fn has_menu(item: &Map<String, Value>, playlist: bool, favorites: bool) -> bool {
    let on = |name: &str| item.get(name) == Some(&Value::Bool(true));
    if playlist {
        return favorites || on("editable") || on("isMember");
    }
    favorites && item.get("jellyfinId").is_some_and(Value::is_string)
}
