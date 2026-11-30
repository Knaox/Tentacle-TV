//! HORS LIGNE (vague 4I, contrat du hors ligne § 3) : une image que l'appareil ne garde pas n'a PAS
//! d'adresse — `null`, jamais une chaîne vide ni celle du serveur (`JellyfinClient::url` rend une
//! chaîne vide pour elle). L'écran montre alors son repli, comme pour une image absente en ligne.

use super::view::FicheView;
use super::view_images::FicheCard;

fn keep(url: &mut Option<String>) {
    if url.as_deref().is_some_and(str::is_empty) {
        *url = None;
    }
}

/// La fiche : décor, lueur, affiche, logo, personnes, générique, galerie.
pub fn fiche(view: &mut FicheView) {
    for url in [
        &mut view.backdrop_url,
        &mut view.halo_url,
        &mut view.poster_url,
        &mut view.logo_url,
    ] {
        keep(url);
    }
    for person in &mut view.people {
        keep(&mut person.image_url);
    }
    for credit in view.cast.crew.iter_mut().chain(view.cast.actors.iter_mut()) {
        keep(&mut credit.image_url);
    }
    view.gallery.retain(|image| !image.url.is_empty());
}

/// Les cartes d'une rangée (saisons, épisodes, filmographie).
pub fn cards(cards: &mut [FicheCard]) {
    for card in cards {
        keep(&mut card.image_url);
    }
}
