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
mod search_top;
mod settings;
mod settings_autosync;
mod settings_continuous;
pub mod settings_crossfade;
mod settings_shared;
pub mod share_playlist;

use gpui::{AnyView, App, AppContext, Window};

use tentacle_gpui_kit::route::Route;

use crate::paths::View;

/// La phrase d'accueil demandée d'avance (`prepare.rs`).
pub fn greeting_prepare(cx: &mut App) {
    home_parts::greeting::prepare(cx);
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
    match view {
        View::Home => cx.new(home::HomeView::new).into(),
        View::Liked => cx.new(liked::LikedView::new).into(),
        View::Playlists => cx.new(|cx| playlists::PlaylistsView::new(window, cx)).into(),
        View::Playlist(id) => cx.new(|cx| playlist::PlaylistView::new(id, cx)).into(),
        View::Search => cx.new(|cx| search::SearchView::new(route, window, cx)).into(),
        View::Settings => cx.new(settings::SettingsView::new).into(),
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
