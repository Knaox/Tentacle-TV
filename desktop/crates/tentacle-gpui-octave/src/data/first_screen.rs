//! Les adresses de pochettes du PREMIER écran de l'accueil d'Octave — ce que la préparation au repos
//! (`prepare.rs`, F-8) demande d'avance au moteur, pour que les images partent à la première image de la page et
//! non deux images plus tard. `components/artwork.rs` compose ces adresses de la même façon.

use super::models::Playlist;
use super::music::Home;
use crate::components::artwork::{mosaic_addresses, thumb_address};

/// Les cartes d'une étagère qui tiennent dans une rangée du premier écran.
const FIRST_ROW: usize = 6;

/// Les adresses de pochettes que le PREMIER écran de l'accueil demandera (`components/artwork.rs` les compose
/// de la même façon) : les raccourcis, la première rangée des deux premières étagères, le rail.
pub fn first_screen_art(home: &Home, playlists: &[Playlist]) -> Vec<String> {
    let mut wanted: Vec<String> = Vec::new();
    let thumbs = |urls: &mut Vec<String>, url: Option<&String>| urls.extend(url.map(|url| thumb_address(url)));
    for track in home.recently_played.iter().take(FIRST_ROW) {
        thumbs(&mut wanted, track.artwork_url.as_ref());
    }
    let for_you = &home.for_you;
    let mut shelves: Vec<Vec<String>> = Vec::new();
    if !for_you.mixes.is_empty() {
        shelves.push(
            for_you
                .mixes
                .iter()
                .take(FIRST_ROW)
                .flat_map(|mix| mosaic_addresses(&mix.mosaic()))
                .collect(),
        );
    }
    for albums in [&for_you.recent_albums, &home.recently_added] {
        if !albums.is_empty() {
            shelves.push(
                albums
                    .iter()
                    .take(FIRST_ROW)
                    .filter_map(|album| album.artwork_url.clone())
                    .collect(),
            );
        }
    }
    wanted.extend(shelves.into_iter().take(2).flatten());
    for playlist in playlists {
        thumbs(&mut wanted, playlist.cover_urls().first());
    }
    let mut seen = std::collections::HashSet::new();
    wanted.retain(|address| seen.insert(address.clone()));
    wanted
}

#[cfg(test)]
#[path = "first_screen_tests.rs"]
mod tests;
