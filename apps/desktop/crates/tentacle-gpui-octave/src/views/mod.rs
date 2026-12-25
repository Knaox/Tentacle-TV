//! Les vues d'Octave, choisies par l'adresse (`OctaveApp.tsx` : `<Routes>` sous `/octave`).

mod album;
mod album_meta;
mod artist;
mod device;
pub mod duplicate_many;
mod external_playlist;
mod home;
mod home_kept;
mod home_parts;
mod import_album;
pub mod import_entry;
mod import_into_view;
pub mod import_playlist;
mod import_playlist_parts;
mod import_playlist_view;
mod library;
mod library_chrome;
mod liked;
mod listening;
pub(crate) mod listening_moves;
mod listening_parts;
mod listening_sides;
mod mix;
mod mood;
mod new_playlist;
mod playlist;
pub mod playlist_chooser;
pub mod playlist_details;
pub mod playlist_members;
mod playlist_members_rows;
mod playlist_members_view;
mod playlist_shown;
mod playlist_suggestions;
mod playlists;
mod resume_card;
mod search;
mod search_field;
mod search_flow;
pub mod search_home;
pub mod search_recent_tracks;
mod search_results;
mod search_suggest;
pub mod search_top;
mod settings;
mod settings_autosync;
mod settings_continuous;
pub mod settings_crossfade;
mod settings_line;
mod settings_shared;
pub mod share_playlist;

use gpui::{AnyView, App, AppContext, Window};

use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{comeback, t};

use crate::paths::View;

/// La phrase d'accueil demandée d'avance (`prepare.rs`).
pub fn greeting_prepare(cx: &mut App) {
    home_parts::greeting::prepare(cx);
}

/// Dit comment se préparent les pages d'Octave quand on les vise (`route::aimed` : la colonne, une carte).
pub fn install_prepares(cx: &mut App) {
    route::on_prepare(cx, "/octave/*", |route, _, cx| {
        let view = View::of(&route.path);
        if !crate::data::scope::serves(&view, cx) {
            return;
        }
        match view {
            View::Album(id) => album::prepare(&id, cx),
            View::Artist(id) => artist::prepare(&id, cx),
            View::Playlist(id) => playlist::prepare(&id, cx),
            View::Library => library::prepare(route, cx),
            View::Liked => liked::prepare(cx),
            _ => {}
        }
    });
}

/// Ce que le bouton de retour dit de cette page, avant que son contenu la nomme (`comeback::name`).
fn name_of(view: &View) -> Option<String> {
    Some(match view {
        View::Home => t!("music:mode.enter"),
        View::Search => t!("music:nav.search"),
        View::Library => t!("music:nav.library"),
        View::Liked => t!("music:nav.liked"),
        View::Playlists => t!("music:nav.playlists"),
        View::Settings => t!("octaveShell:settings.nav"),
        View::Device => t!("music:nav.offline"),
        _ => return None,
    })
}

/// La vue de cette adresse.
pub fn build(route: &Route, window: &mut Window, cx: &mut App) -> AnyView {
    let view = View::of(&route.path);
    // Une page qu'Octave ne sert pas maintenant (hors ligne : le catalogue) mène à l'accueil (`modeScope`).
    let view = if crate::data::scope::serves(&view, cx) {
        view
    } else {
        View::Redirect(crate::paths::HOME)
    };
    if let Some(name) = name_of(&view) {
        comeback::name(name, cx);
    }
    match view {
        View::Home => cx.new(home::HomeView::new).into(),
        View::Liked => cx.new(liked::LikedView::new).into(),
        View::Playlists => cx.new(|cx| playlists::PlaylistsView::new(window, cx)).into(),
        View::Playlist(id) => cx.new(|cx| playlist::PlaylistView::new(id, cx)).into(),
        View::Search => cx.new(|cx| search::SearchView::new(route, window, cx)).into(),
        View::Settings => cx.new(settings::SettingsView::new).into(),
        View::Listening => cx.new(listening::ListeningView::new).into(),
        View::Device => cx.new(|cx| device::DeviceView::new(route, cx)).into(),
        View::HomeMix(id) => cx.new(|cx| mix::MixView::new(id, cx)).into(),
        View::Mood(id) => cx.new(|cx| mood::MoodView::new(id, cx)).into(),
        View::ExternalPlaylist(key) => cx
            .new(|cx| external_playlist::ExternalPlaylistView::new(key, cx))
            .into(),
        View::Library => cx.new(|cx| library::LibraryView::new(route, cx)).into(),
        View::Artist(id) => cx.new(|cx| artist::ArtistView::new(id, cx)).into(),
        View::Album(id) => cx.new(|cx| album::AlbumView::new(id, cx)).into(),
        // La page d'arrivée tout de suite, et l'adresse remplacée derrière (pas d'entrée d'historique).
        View::Redirect(to) => {
            cx.defer(move |cx| tentacle_gpui_kit::route::replace(to, cx));
            build(&Route::from(to), window, cx)
        }
    }
}
