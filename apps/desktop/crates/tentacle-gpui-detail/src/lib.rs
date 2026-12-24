//! La fiche : film, série, personne, collection, bandes-annonces, hors ligne des films.
//!
//! Session `fiche` (vague 4). Une vue seulement : toute donnée et toute règle passent par
//! `tentacle-client` (`ask(Intent) → Answer`).

mod ask;
mod clock;
mod media;
mod paint;
mod person;
mod text;

use gpui::AppContext as _;
use tentacle_gpui_kit::route::{self, Chrome};

/// Branche la crate dans l'app (routes, raccourcis, globaux) : appelée une fois par le binaire.
pub fn init(cx: &mut gpui::App) {
    // D-7 : les cartes préparent la fiche au survol tenu (`prefetch_on_hold` du kit) — elle se déclare.
    tentacle_gpui_kit::arrival::set_detail_prefetch(cx, prefetch);
    // La fiche est une page PLEINE du web (hors `AppLayout` : ni barre du haut, son propre Retour).
    route::register_with(cx, "/media/:itemId", Chrome::Shell, |route, params, window, cx| {
        let item_id = params.get("itemId").cloned().unwrap_or_default();
        let season = route.query_value(media::SEASON_PARAM).map(str::to_owned);
        cx.new(|cx| media::MediaPage::new(item_id, season, window, cx)).into()
    });
    route::on_prepare(cx, "/person/:personId", |_, params, cx| {
        if let Some(id) = params.get("personId") {
            person::prepare(id, cx);
        }
    });
    // La page d'une personne : pleine fenêtre elle aussi, son propre Retour.
    route::register_with(cx, "/person/:personId", Chrome::Shell, |route, params, _, cx| {
        let person_id = params.get("personId").cloned().unwrap_or_default();
        let role = route.query_value("role").map(str::to_owned);
        cx.new(|cx| person::PersonPage::new(person_id, role, cx)).into()
    });
}

/// Prépare D'AVANCE la fiche d'un titre — au survol tenu de sa carte (`engine::prefetch`), sous la même
/// clé et au même type que la `Resource::cached` de la fiche : ouverte, elle se montre dans l'image du clic
/// (D-7). Puis son image de scène : sans elle, la fiche attendait encore un aller-retour après sa vue. Une
/// réponse encore fraîche ou une demande en vol : rien ne part.
pub fn prefetch(cx: &mut gpui::App, item_id: &str) {
    let wanted = item_id.to_owned();
    let key = tentacle_gpui_kit::engine::QueryKey::new("detail.view", &wanted);
    let scene = |view: &tentacle_client::FicheView, cx: &mut gpui::App| {
        if let Some(url) = view.backdrop_url.as_deref().or(view.poster_url.as_deref()) {
            tentacle_gpui_kit::images::warm(url, cx);
        }
        // Son logo, à la taille où la scène le montrera.
        if let Some(window) = cx.windows().first().copied() {
            let _ = window.update(cx, |_, window, cx| media::title::warm(view, window, cx));
        }
    };
    let ask = move |client| ask::fiche_view(client, wanted);
    tentacle_gpui_kit::engine::prefetch_then(cx, key, media::FRESH, ask, scene);
}
