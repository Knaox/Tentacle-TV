//! L'accueil d'Octave HORS LIGNE (vague 4J, J-7) : le moteur rend un accueil fait de ce que l'appareil
//! garde — vos playlists (l'étagère d'en ligne), puis les albums gardés et les titres gardés SEULS. Ces
//! deux étagères-ci n'existent que si la réponse les porte (`keptAlbums`, `keptTracks`) : l'écran ne sait
//! pas qu'il est hors ligne. Un accueil sans rien du tout dit comment garder de la musique.

use gpui::{AnyElement, Context, Entity, Window, prelude::*};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;

use super::home::HomeView;
use super::home_parts::shelf;
use crate::components::cards::{CardItem, card_grid};
use crate::components::hover::HoverTrack;
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::music::Home;

/// Les albums gardés (cartes) et les titres gardés seuls (liste), à la suite de l'accueil.
pub fn kept_shelves(
    home: &Home,
    width: f32,
    hover: &HoverTrack,
    me: &Entity<HomeView>,
    window: &mut Window,
    cx: &mut Context<HomeView>,
) -> Vec<AnyElement> {
    let mut sections = Vec::new();
    if !home.kept_albums.is_empty() {
        let items: Vec<CardItem> = home.kept_albums.iter().cloned().map(CardItem::Album).collect();
        let cards = card_grid(&items, width, hover, me, |view| &mut view.hover, window, cx);
        sections.push(shelf(t!("musicOffline:view.albums"), None, cards.into_any_element()));
    }
    if !home.kept_tracks.is_empty() {
        let shape = ListShape {
            row: RowShape {
                artwork: true,
                album: true,
            },
            ..ListShape::default()
        };
        let list = track_list("octave-home-kept", &home.kept_tracks, "home:kept", shape, window, cx);
        sections.push(shelf(t!("musicOffline:view.tracks"), None, list.into_any_element()));
    }
    sections
}

/// Un accueil sans rien à montrer (hors ligne, rien de gardé) : comment garder de la musique.
pub fn nothing(home: &Home) -> Option<AnyElement> {
    let empty = home.recently_played.is_empty()
        && home.recently_added.is_empty()
        && home.most_played.is_empty()
        && home.playlists.is_empty()
        && home.kept_albums.is_empty()
        && home.kept_tracks.is_empty()
        && home.for_you.mixes.is_empty()
        && home.for_you.recent_albums.is_empty()
        && home.for_you.recent_artists.is_empty()
        && home.for_you.because.is_empty();
    empty.then(|| {
        crate::components::empty::empty(
            Some(Icon::WifiSlash),
            t!("musicOffline:view.empty"),
            Some(t!("musicOffline:view.emptyHint")),
            Vec::new(),
        )
        .into_any_element()
    })
}
