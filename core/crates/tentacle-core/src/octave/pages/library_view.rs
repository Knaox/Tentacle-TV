//! UN RAYON DE LA BIBLIOTHÈQUE, prêt à poser (`octave.libraryView`) : « Vos favoris » en tête dans l'ordre personnel, puis le
//! reste, page après page. L'écran ne fait que mettre en colonnes.
//!
//! La première page porte tous les favoris ; les suivantes, le reste seulement (`next` se redemande par `cursor`). Un favori
//! n'est jamais redit dans le reste, d'où qu'il vienne.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::shelves_now::{order_of, shelves_now};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::lists::shelves::{ShelfItem, ShelfRef, arrange_shelf, shelf_key_of, shelf_playlist_key};
use crate::octave::mode::settings::{LIBRARY_ALBUM_SORT_KEY, parse_album_sort};
use crate::octave::net::MusicCall;
use crate::octave::rows;

/// Une page d'albums ou d'artistes (celle des crochets d'avant).
const PAGE: u32 = 60;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveLibraryAsk")]
pub struct LibraryAsk {
    /// `playlists`, `albums` ou `artists`.
    pub tab: String,
    /// Le tri des albums ; absent : celui que l'appareil retient.
    #[serde(default)]
    #[ts(optional)]
    pub sort: Option<String>,
    /// La suite : le `next` de la page d'avant.
    #[serde(default)]
    #[ts(optional)]
    pub cursor: Option<String>,
}

/// Un élément d'un rayon, et sa clé de rubrique (celle des gestes d'ordre).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveLibraryItem")]
pub enum LibraryItem {
    Album {
        key: String,
        #[ts(type = "Record<string, unknown>")]
        album: Value,
    },
    Artist {
        key: String,
        #[ts(type = "Record<string, unknown>")]
        artist: Value,
    },
    /// `entry` : `{ kind: "library" | "external", playlist }`.
    Playlist {
        key: String,
        #[ts(type = "Record<string, unknown>")]
        entry: Value,
    },
}

/// Quelles sections se rangent à la main.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveLibraryOrdered")]
pub struct Ordered {
    pub favorites: bool,
    pub rest: bool,
    /// Hors ligne aussi : ce rayon est là en entier (les playlists).
    pub offline: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveLibraryView")]
pub struct LibraryView {
    pub favorites: Vec<LibraryItem>,
    pub rest: Vec<LibraryItem>,
    /// La page suivante ; `null` : c'est la fin.
    pub next: Option<String>,
    pub ordered: Ordered,
}

/// Les éléments d'une réponse : une page (`{ items, cursor }`), ou toute la liste.
pub(super) fn listing_of(answer: &Value) -> Vec<Value> {
    let list = answer.as_array().or_else(|| answer["items"].as_array());
    list.cloned().unwrap_or_default()
}

/// Une rubrique : comment ses éléments se nomment, et si son reste suit aussi l'ordre personnel.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Albums,
    Artists,
    Playlists,
}

/// Une rubrique rangée : chaque élément avec sa clé.
#[derive(Default)]
pub(super) struct Arranged {
    pub favorites: Vec<(String, Value)>,
    pub rest: Vec<(String, Value)>,
}

impl Section {
    pub(super) fn of(name: &str) -> Self {
        match name {
            "albums" => Self::Albums,
            "artists" => Self::Artists,
            _ => Self::Playlists,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Albums => "albums",
            Self::Artists => "artists",
            Self::Playlists => "playlists",
        }
    }

    pub(super) fn key(self, item: &Value) -> String {
        match self {
            Self::Playlists => shelf_playlist_key(item),
            _ => shelf_key_of(item),
        }
    }

    /// Une playlist de la liste du compte, telle qu'une rubrique la porte.
    fn entry(self, item: &Value) -> Value {
        match self {
            Self::Playlists => serde_json::json!({ "kind": "library", "playlist": item }),
            _ => item.clone(),
        }
    }

    /// Son drapeau ; une playlist d'extension n'est là que parce qu'elle est favorite.
    fn favorite(self, item: &Value) -> Option<bool> {
        match self {
            Self::Playlists if item["kind"] == "external" => Some(true),
            Self::Playlists => item["playlist"]["favorite"].as_bool(),
            _ => item["favorite"].as_bool(),
        }
    }

    fn told(self, (key, item): (String, Value)) -> LibraryItem {
        match self {
            Self::Albums => LibraryItem::Album { key, album: item },
            Self::Artists => LibraryItem::Artist { key, artist: item },
            Self::Playlists => LibraryItem::Playlist { key, entry: item },
        }
    }

    /// `arrange_shelf`, sur les éléments eux-mêmes. PUR.
    pub(super) fn arrange(self, listing: &[Value], shelves: Option<&Value>) -> Arranged {
        let mut listing: Vec<Value> = listing.iter().map(|item| self.entry(item)).collect();
        let keyed = |items: &[Value]| -> Vec<ShelfItem> {
            let one = |item: &Value| ShelfItem {
                key: self.key(item),
                favorite: self.favorite(item),
            };
            items.iter().map(one).collect()
        };
        let mut listed = keyed(&listing);
        let Some(shelves) = shelves else {
            let keys = listed.into_iter().map(|item| item.key);
            return Arranged {
                rest: keys.zip(listing).collect(),
                favorites: Vec::new(),
            };
        };
        let mut served = shelves[self.name()].as_array().cloned().unwrap_or_default();
        let known = keyed(&served);
        let order = order_of(shelves, self.name());
        let places = arrange_shelf(&known, &listed, &order, self == Self::Playlists);
        let mut take = |place: &ShelfRef| match *place {
            ShelfRef::Listing(at) => (std::mem::take(&mut listed[at].key), std::mem::take(&mut listing[at])),
            ShelfRef::Favorites(at) => (known[at].key.clone(), std::mem::take(&mut served[at])),
        };
        Arranged {
            favorites: places.favorites.iter().map(&mut take).collect(),
            rest: places.rest.iter().map(|at| take(&ShelfRef::Listing(*at))).collect(),
        }
    }
}

async fn page_of(context: &CoreContext, section: Section, ask: &LibraryAsk) -> Result<Value, Refusal> {
    let (cursor, limit) = (ask.cursor.clone(), Some(Value::from(PAGE)));
    let call = match section {
        Section::Playlists => MusicCall::Playlists,
        Section::Artists => MusicCall::Artists { cursor, limit },
        Section::Albums => {
            let kept = context.services.store.get(LIBRARY_ALBUM_SORT_KEY).await.ok().flatten();
            let sort = parse_album_sort(ask.sort.as_deref().or(kept.as_deref()));
            MusicCall::Albums {
                cursor,
                limit,
                sort: Some(sort.to_owned()),
            }
        }
    };
    rows::music_rows(context, call).await
}

pub async fn library_view(context: &CoreContext, ask: &LibraryAsk) -> Result<LibraryView, Refusal> {
    let section = Section::of(&ask.tab);
    let page = page_of(context, section, ask).await?;
    let shelves = shelves_now(context).await;
    let arranged = section.arrange(&listing_of(&page), shelves.as_ref());
    let first = ask.cursor.is_none();
    let told = |items: Vec<(String, Value)>| items.into_iter().map(|item| section.told(item)).collect();
    Ok(LibraryView {
        // Une page de plus ne redit pas les favoris : ils sont tous en tête.
        favorites: if first { told(arranged.favorites) } else { Vec::new() },
        rest: told(arranged.rest),
        next: page["cursor"]
            .as_str()
            .filter(|cursor| !cursor.is_empty())
            .map(str::to_owned),
        ordered: Ordered {
            favorites: shelves.is_some(),
            rest: shelves.is_some() && section == Section::Playlists,
            offline: section == Section::Playlists,
        },
    })
}
