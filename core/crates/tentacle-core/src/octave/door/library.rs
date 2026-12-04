//! L'historique de la recherche et les favoris de la bibliothèque, tels
//! qu'ils traversent la porte.

use serde::{Deserialize, Serialize};

use crate::context::CoreContext;
use crate::door::Refusal;
use serde_json::Value;
use ts_rs::TS;

use super::Unknown;
use crate::octave::lists::shelves::{
    ShelfArrangement, ShelfItem, add_place, arrange_shelf, can_move_to_top, is_shared_playlist, parse_shelf_order,
    parse_shelf_section, shelf_key_of, shelf_list_key, shelf_order_after_move, shelf_playlist_key,
};
use crate::octave::search_history::{
    MUSIC_SEARCH_HISTORY_MAX, MusicSearchHistory, MusicSearchHistoryForget, MusicSearchTrackEntry,
    forget_in_search_history, merge_search_history, normalize_search_query, parse_search_history_add,
    parse_search_history_forget, search_query_key,
};
use crate::octave::search_history_device::{
    DEVICE_QUERIES_MAX, RECENT_MUSIC_SEARCHES_KEY, RECENT_QUERIES_SHOWN, RECENT_SEARCH_TRACKS_KEY, RECENT_TRACKS_SHOWN,
    SEARCH_HISTORY_SYNCED_KEY, TrackGesture, device_tracks_after, push_recent_music_search, read_device_search_history,
    remove_recent_music_search,
};

/// L'historique de la recherche (capacité `music.searchHistory`, et sa copie sur l'appareil).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum SearchHistoryAsk {
    /// Une requête tapée : sa forme gardée et sa clé de comparaison.
    Normalize {
        #[ts(type = "unknown")]
        value: Unknown,
    },
    /// Des entrées à ajouter (le corps d'un `POST`), validées puis fusionnées.
    Add {
        #[serde(default)]
        current: MusicSearchHistory,
        #[ts(type = "unknown")]
        body: Unknown,
        now: f64,
        #[serde(default)]
        #[ts(optional)]
        max: Option<usize>,
    },
    /// Une entrée à effacer, ou tout.
    Forget {
        #[serde(default)]
        current: MusicSearchHistory,
        #[ts(type = "unknown")]
        body: Unknown,
    },
    /// L'historique gardé sur l'appareil (`tentacle_octave_recent_searches`,
    /// `tentacle_octave_recent_search_tracks`, lus par le stockage de l'hôte),
    /// avec un geste éventuel — qui s'y écrit.
    Device {
        now: f64,
        /// Une requête validée : elle passe en tête.
        #[serde(default)]
        #[ts(optional)]
        push: Option<String>,
        /// Une requête à oublier.
        #[serde(default)]
        #[ts(optional)]
        remove: Option<String>,
        /// Un titre LANCÉ depuis des résultats (« Titres récemment recherchés », `useSearchPickRecorder`) :
        /// son instantané passe en tête.
        #[serde(default)]
        #[ts(optional, type = "Record<string, unknown>")]
        pick_track: Option<Unknown>,
        /// La clé d'un titre à oublier.
        #[serde(default)]
        #[ts(optional)]
        forget_track: Option<String>,
        /// « Tout effacer » : recherches ET titres.
        #[serde(default)]
        #[ts(optional)]
        clear: Option<bool>,
        /// L'historique du COMPTE à recopier sur l'appareil (`writeDeviceSearchHistory`) : ce qui s'affiche hors
        /// ligne et avant la réponse du serveur.
        #[serde(default)]
        #[ts(optional)]
        mirror: Option<MusicSearchHistory>,
        /// Vrai : l'historique de l'appareil vient d'être versé au compte (`markDeviceHistorySynced`, une fois) ;
        /// faux : seulement demander s'il l'a été (`synced` de la réponse).
        #[serde(default)]
        #[ts(optional)]
        mark_synced: Option<bool>,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct SearchHistoryTold {
    /// L'historique après le geste ; `null` : le corps était mal formé.
    pub history: Option<MusicSearchHistory>,
    /// `normalize` : la forme gardée ; `null` : trop courte, trop longue, pas du texte.
    pub text: Option<String>,
    /// `normalize` : la clé de comparaison (sans casse ni espaces doublés).
    pub key: Option<String>,
    /// `forget` : ce qui a été compris ; `null` : mal formé (rien n'est effacé).
    pub forgot: Option<MusicSearchHistoryForget>,
    /// `device` : ce que la recherche vide montre (huit recherches).
    pub recent_queries: Vec<String>,
    /// … et six titres.
    pub recent_tracks: Vec<MusicSearchTrackEntry>,
    /// `device` : les recherches de l'appareil après `push` ou `remove` (déjà écrites).
    pub device_searches: Option<Vec<String>>,
    /// `device` avec `markSynced` (vrai : le poser ; faux : seulement le lire) : l'historique de l'appareil a déjà
    /// été versé au compte (`deviceHistorySynced`). Absent sinon (la forme d'avant, en parité).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub synced: Option<bool>,
}

pub async fn search_history(context: &CoreContext, ask: SearchHistoryAsk) -> Result<SearchHistoryTold, Refusal> {
    let store = &context.services.store;
    let host = |error: crate::host::HostError| Refusal(error.code());
    Ok(match ask {
        SearchHistoryAsk::Normalize { value } => SearchHistoryTold {
            text: normalize_search_query(Some(&value)),
            key: value.as_str().map(search_query_key),
            ..SearchHistoryTold::default()
        },
        SearchHistoryAsk::Add {
            current,
            body,
            now,
            max,
        } => SearchHistoryTold {
            history: parse_search_history_add(&body, now)
                .map(|add| merge_search_history(&current, &add, max.unwrap_or(MUSIC_SEARCH_HISTORY_MAX))),
            ..SearchHistoryTold::default()
        },
        SearchHistoryAsk::Forget { current, body } => {
            let forgot = parse_search_history_forget(&body);
            SearchHistoryTold {
                history: forgot.as_ref().map(|forget| forget_in_search_history(&current, forget)),
                forgot,
                ..SearchHistoryTold::default()
            }
        }
        SearchHistoryAsk::Device {
            now,
            push,
            remove,
            pick_track,
            forget_track,
            clear,
            mirror,
            mark_synced,
        } => {
            if let Some(mirror) = &mirror {
                let queries: Vec<&str> = mirror
                    .queries
                    .iter()
                    .take(DEVICE_QUERIES_MAX)
                    .map(|entry| entry.text.as_str())
                    .collect();
                let tracks: Vec<&MusicSearchTrackEntry> = mirror.tracks.iter().take(MUSIC_SEARCH_HISTORY_MAX).collect();
                let _ = store.set_json(RECENT_MUSIC_SEARCHES_KEY, &queries).await;
                let _ = store.set_json(RECENT_SEARCH_TRACKS_KEY, &tracks).await;
            }
            if mark_synced == Some(true) {
                let _ = store.set_json(SEARCH_HISTORY_SYNCED_KEY, &true).await;
            }
            let synced = match mark_synced {
                Some(_) => Some(store.get(SEARCH_HISTORY_SYNCED_KEY).await.map_err(host)?.as_deref() == Some("true")),
                None => None,
            };
            if clear == Some(true) {
                let _ = store.set_json(RECENT_MUSIC_SEARCHES_KEY, &Vec::<String>::new()).await;
                let _ = store.set_json(RECENT_SEARCH_TRACKS_KEY, &Vec::<Value>::new()).await;
            }
            let searches = store.get(RECENT_MUSIC_SEARCHES_KEY).await.map_err(host)?;
            let mut tracks = store.get(RECENT_SEARCH_TRACKS_KEY).await.map_err(host)?;
            let track_gesture = match (&pick_track, &forget_track) {
                (Some(track), _) => Some(TrackGesture::Pick(track)),
                (None, Some(key)) => Some(TrackGesture::Forget(key)),
                (None, None) => None,
            };
            if let Some(next) = track_gesture.and_then(|gesture| device_tracks_after(tracks.as_deref(), gesture, now)) {
                // Un stockage plein ou refusé : la page marche quand même.
                let _ = store.set_json(RECENT_SEARCH_TRACKS_KEY, &next).await;
                tracks = Some(serde_json::to_string(&next).unwrap_or_default());
            }
            let (device_searches, write) = match (&push, &remove) {
                (Some(query), _) => {
                    let (list, write) = push_recent_music_search(searches.as_deref(), query);
                    (Some(list), write)
                }
                (None, Some(query)) => (Some(remove_recent_music_search(searches.as_deref(), query)), true),
                (None, None) => (None, false),
            };
            // Un stockage plein ou refusé : la page marche quand même (comme `writeJson`).
            if let Some(list) = device_searches.as_ref().filter(|_| write) {
                let _ = store.set_json(RECENT_MUSIC_SEARCHES_KEY, list).await;
            }
            let history = read_device_search_history(searches.as_deref(), tracks.as_deref(), now);
            SearchHistoryTold {
                recent_queries: history
                    .queries
                    .iter()
                    .take(RECENT_QUERIES_SHOWN.min(DEVICE_QUERIES_MAX))
                    .map(|entry| entry.text.clone())
                    .collect(),
                recent_tracks: history.tracks.iter().take(RECENT_TRACKS_SHOWN).cloned().collect(),
                history: Some(history),
                device_searches,
                synced,
                ..SearchHistoryTold::default()
            }
        }
    })
}

/// Les rubriques de la bibliothèque : favoris en tête, ordre personnel.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum ShelvesAsk {
    /// La rubrique rangée : ses favoris en tête, puis le reste.
    Arrange {
        /// Les favoris servis par le serveur, dans n'importe quel ordre.
        favorites: Vec<ShelfItem>,
        /// La liste de la rubrique, dans l'ordre de la source.
        listing: Vec<ShelfItem>,
        /// L'ordre personnel de la rubrique (des clés).
        order: Vec<String>,
        /// Ranger aussi le reste par l'ordre personnel (les playlists).
        order_rest: bool,
    },
    /// Un glisser dans une section affichée (`to: 0` : « Mettre en haut »).
    Move {
        order: Vec<String>,
        section: Vec<String>,
        key: String,
        to: i64,
        #[serde(default)]
        keep: Vec<String>,
    },
    /// Lire ce qui vient d'un client ou du serveur : une rubrique, un ordre, la clé d'un élément.
    Parse {
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        section: Option<Unknown>,
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        order: Option<Unknown>,
        /// Un album, un artiste : sa clé de rubrique.
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        item: Option<Unknown>,
        /// Une playlist d'une rubrique (`{ kind, playlist }`).
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        playlist: Option<Unknown>,
    },
    /// Où entre un titre ajouté à une playlist.
    AddPlace {
        /// Le partage de la playlist (`MusicPlaylist.sharing`), s'il y en a un.
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        sharing: Option<Unknown>,
        /// Le serveur date l'ajout aussitôt (`music.addOnTop`).
        on_top: bool,
        /// La place « à la fin », telle que l'appelant la connaît.
        #[serde(default)]
        #[ts(optional, type = "number")]
        end: Option<Unknown>,
        /// Où la playlist fait entrer ses nouveaux titres (`music.newTracksPlace`) : « top » | « bottom ».
        #[serde(default)]
        #[ts(optional)]
        new_tracks: Option<String>,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ShelvesTold {
    pub arrangement: Option<ShelfArrangement>,
    /// `move` : l'ordre à garder ; `parse` : l'ordre reçu, validé.
    pub order: Option<Vec<String>>,
    /// `move` : « Mettre en haut » a un sens pour cette clé.
    pub can_move_to_top: bool,
    /// `parse` : la rubrique (« albums », « artists », « playlists »).
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub section: Option<crate::wire::FixedStr>,
    /// `parse` : la clé de préférence de la rubrique (`library:<rubrique>`).
    pub list_key: Option<String>,
    /// `parse` : la clé de l'élément dans sa rubrique.
    pub key: Option<String>,
    pub playlist_key: Option<String>,
    /// `addPlace` : `0` (en tête), sinon `end` (`null` : la fin).
    #[ts(type = "number | null")]
    pub place: Option<Value>,
    /// `addPlace` : la playlist est partagée.
    pub shared: bool,
}

pub fn shelves(ask: ShelvesAsk) -> ShelvesTold {
    match ask {
        ShelvesAsk::Arrange {
            favorites,
            listing,
            order,
            order_rest,
        } => ShelvesTold {
            arrangement: Some(arrange_shelf(&favorites, &listing, &order, order_rest)),
            ..ShelvesTold::default()
        },
        ShelvesAsk::Move {
            order,
            section,
            key,
            to,
            keep,
        } => ShelvesTold {
            order: Some(shelf_order_after_move(&order, &section, &key, to, &keep)),
            can_move_to_top: can_move_to_top(&section, &key),
            ..ShelvesTold::default()
        },
        ShelvesAsk::Parse {
            section,
            order,
            item,
            playlist,
        } => {
            let section = section.as_ref().and_then(parse_shelf_section);
            ShelvesTold {
                list_key: section.map(shelf_list_key),
                section,
                order: order.as_ref().and_then(parse_shelf_order),
                key: item.as_ref().map(shelf_key_of),
                playlist_key: playlist.as_ref().map(shelf_playlist_key),
                ..ShelvesTold::default()
            }
        }
        ShelvesAsk::AddPlace {
            sharing,
            on_top,
            end,
            new_tracks,
        } => ShelvesTold {
            shared: is_shared_playlist(sharing.as_ref()),
            place: add_place(sharing.as_ref(), on_top && new_tracks.as_deref() != Some("bottom"), end),
            ..ShelvesTold::default()
        },
    }
}
