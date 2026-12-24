//! Les favoris de la bibliothèque (« étagères » : `useMusicShelves`, `useToggleShelfFavorite`) : le cœur d'un
//! album, d'un artiste, d'une playlist DE LA BIBLIOTHÈQUE. Lus par `octave.music` › `shelves`, posés par
//! `shelfFavorite` ; plein AU CLIC (optimiste), rendu à l'état d'avant si le moteur refuse. Rien sans la
//! capacité `octave.libraryFavorites`. Les éléments d'une extension ne sont pas portés (rapport).

use std::collections::{HashMap, HashSet};

use gpui::{App, Global};
use serde_json::{Value, json};
use tentacle_client::MusicCall;
use tentacle_gpui_kit::{components, engine, t};

use super::music::music;

#[derive(Default)]
struct Shelves {
    /// Les identifiants Jellyfin des favoris, par rubrique (« albums », « artists », « playlists »).
    known: Option<HashMap<&'static str, HashSet<String>>>,
    loading: bool,
    /// Les gestes en vol ou acquis depuis la dernière lecture.
    overrides: HashMap<String, bool>,
}

impl Global for Shelves {}

const SECTIONS: [&str; 3] = ["albums", "artists", "playlists"];

fn ids_of(section: &str, list: &Value) -> HashSet<String> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let item = if section == "playlists" {
                &item["playlist"]
            } else {
                item
            };
            item["jellyfinId"].as_str().map(str::to_owned)
        })
        .collect()
}

fn reload(cx: &mut App) {
    let state = cx.default_global::<Shelves>();
    if state.loading {
        return;
    }
    state.loading = true;
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let told = music(&client, MusicCall::Shelves).await.ok();
        cx.update(|cx| {
            let state = cx.default_global::<Shelves>();
            state.loading = false;
            if let Some(told) = told {
                state.known = Some(
                    SECTIONS
                        .into_iter()
                        .map(|section| (section, ids_of(section, &told[section])))
                        .collect(),
                );
                state.overrides.clear();
            }
            crate::components::fade::poke(cx);
        });
    })
    .detach();
}

/// Le favori de cet élément ; `None` sans la capacité, ou tant que les favoris n'ont pas répondu.
pub fn favorite(section: &'static str, jellyfin_id: &str, cx: &mut App) -> Option<bool> {
    if !tentacle_gpui_kit::cards::shared::feature_available(cx, "octave.libraryFavorites") {
        return None;
    }
    let state = cx.default_global::<Shelves>();
    if let Some(on) = state.overrides.get(jellyfin_id) {
        return Some(*on);
    }
    match &state.known {
        Some(known) => Some(known.get(section).is_some_and(|ids| ids.contains(jellyfin_id))),
        None => {
            reload(cx);
            None
        }
    }
}

pub fn toggle(section: &'static str, jellyfin_id: String, favorite: bool, cx: &mut App) {
    cx.default_global::<Shelves>()
        .overrides
        .insert(jellyfin_id.clone(), favorite);
    crate::components::fade::poke(cx);
    let request = json!({ "section": section, "jellyfinId": jellyfin_id, "favorite": favorite });
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let done = music(&client, MusicCall::ShelfFavorite { request }).await.is_ok();
        cx.update(|cx| {
            if done {
                // Les favoris relus : la rubrique « Vos favoris » et les cœurs se suivent.
                cx.default_global::<Shelves>().loading = false;
                reload(cx);
            } else {
                cx.default_global::<Shelves>().overrides.remove(&jellyfin_id);
                components::toast::failed(cx, t!("music:common.error"));
                crate::components::fade::poke(cx);
            }
        });
    })
    .detach();
}
