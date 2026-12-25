//! Parcourir : accueil, bibliothèques, Ma liste, favoris, recherche, « Pour vous », Affiner.
//!
//! Session `parcourir` (vague 4). Une vue seulement : toute donnée et toute règle passent par
//! `tentacle-client` (`ask(Intent) → Answer`).

mod ask;
mod card_density;
mod deletion;
mod frame;
mod home;
mod library;
mod light;
mod lists;
mod not_found;
mod preview_port;
mod reco;
mod refine;
mod search;
mod share;
mod titles;

use gpui::prelude::*;
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::route;

/// Branche la crate dans l'app (routes, raccourcis, globaux) : appelée une fois par le binaire.
pub fn init(cx: &mut gpui::App) {
    preview_port::install(cx);
    card_density::install(cx);
    share::init(cx);
    search::palette::install(cx);
    // La filmographie hors bibliothèque, sous la page d'une personne (`fiche`).
    search::external::person::install(cx);
    // Les volets absents de la saga d'une fiche (`fiche`) ; la mémoire des titres absents suit la séance.
    titles::saga_slot::install(cx);
    titles::store::install(cx);
    // Le champ de recherche de la barre et ⌘K : la palette.
    bar::provide(cx, BarAction::Search, |_, window, cx| search::palette::open(window, cx));
    route::register(cx, "/", |_, _, _, cx| cx.new(home::HomePage::new).into());
    route::register(cx, "/recommendations", |_, _, _, cx| cx.new(reco::RecoPage::new).into());
    route::register(cx, "/recommendations/refine", |_, _, window, cx| {
        cx.new(|cx| refine::RefinePage::new(window, cx)).into()
    });
    // L'étape de Ma liste et le regroupement de Mes favoris suivent l'adresse, la page restant en place.
    for list in [
        tentacle_client::UserList::Watchlist,
        tentacle_client::UserList::Favorites,
    ] {
        let path = lists::address::path_of(list);
        route::keep_in_place(cx, path);
        route::register(cx, path, move |route, _, window, cx| {
            cx.new(|cx| lists::ListPage::new(list, route, window, cx)).into()
        });
    }
    // Ce que demande chaque page, d'avance, quand sa ligne de la colonne est visée.
    route::on_prepare(cx, "/", |_, _, cx| home::prepare(cx));
    route::on_prepare(cx, "/library/:libraryId", |route, params, cx| {
        if let (Some(id), false) = (params.get("libraryId"), route.address().contains('?')) {
            library::prepare(id, cx);
        }
    });
    for list in [
        tentacle_client::UserList::Watchlist,
        tentacle_client::UserList::Favorites,
    ] {
        route::on_prepare(cx, lists::address::path_of(list), move |route, _, cx| {
            lists::prepare(list, route, cx)
        });
    }
    route::on_prepare(cx, "/recommendations", |_, _, cx| reco::prepare(cx));
    route::on_prepare(cx, "/search", |_, _, cx| search::palette::prepare(cx));
    // La recherche reste en place quand son adresse suit la frappe, l'onglet, un parcours.
    route::keep_in_place(cx, "/search");
    route::register(cx, "/search", |route, _, window, cx| {
        let query = route.query_value("q").map(str::to_owned);
        let tab = route.query_value("tab").map(str::to_owned);
        cx.new(|cx| search::SearchPage::new(query, tab.as_deref(), window, cx))
            .into()
    });
    route::register(cx, "/library/:libraryId", |route, params, window, cx| {
        let id = params.get("libraryId").cloned().unwrap_or_default();
        // L'état de la grille vit dans l'adresse (`?q=…&genres=…`, `useLibraryBrowseState`).
        let address = route.address();
        let query = address
            .split_once('?')
            .map(|(_, rest)| rest.split('#').next().unwrap_or_default().to_owned())
            .unwrap_or_default();
        cx.new(|cx| library::LibraryPage::new(id, query, window, cx)).into()
    });
}
