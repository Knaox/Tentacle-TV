//! Ce qu'une CARTE savait déjà d'un album (titre, pochette, artistes) : la vue d'arrivée le montre
//! dans l'image du clic, avant la réponse (`rememberAlbumPreview` du web, la règle de
//! l'instantané). Borné : les plus anciens partent.

use std::collections::VecDeque;

use gpui::{App, Global};

use super::models::Album;

const KEEP: usize = 64;

#[derive(Default)]
struct Known(VecDeque<(String, Album)>);

impl Global for Known {}

/// Une carte vient d'être cliquée : son album est gardé sous l'identifiant de l'adresse.
pub fn remember_album(id: &str, album: &Album, cx: &mut App) {
    let known = cx.default_global::<Known>();
    known.0.retain(|(key, _)| key != id);
    known.0.push_front((id.to_owned(), album.clone()));
    known.0.truncate(KEEP);
}

pub fn album(id: &str, cx: &App) -> Option<Album> {
    cx.try_global::<Known>()?
        .0
        .iter()
        .find(|(key, _)| key == id)
        .map(|(_, album)| album.clone())
}
