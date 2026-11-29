//! Ce que la coquille fait de la page affichée quand l'adresse change : la GARDER en place (même
//! page du web, motifs gardés), ou partir SANS sortie (une arrivée qu'un rideau couvre déjà).
use gpui::App;

use super::{Pattern, Route, Router, keys, navigate, replace};

/// La page de ce motif RESTE quand l'adresse change sans quitter les motifs gardés ni la page du web
/// (la recherche dont l'adresse suit la frappe, `?q=…` ; les vues d'Octave, `/octave` et
/// `/octave/*`) : la coquille ne la reconstruit pas, elle la réveille — la page relit
/// `route::current` (par `route::observe`). Sans cela, une adresse nouvelle fait une page neuve.
pub fn keep_in_place(cx: &mut App, pattern: &str) {
    let pattern = Pattern::parse(pattern);
    let router = cx.global_mut::<Router>();
    if !router.kept.contains(&pattern) {
        router.kept.push(pattern);
    }
}

/// D'une adresse à l'autre, la page reste-t-elle ? Les deux adresses sont GARDÉES (un motif de
/// `keep_in_place` chacune — un même groupe : `/octave` et `/octave/*`) et c'est la même page du web.
pub fn stays_in_place(from: &Route, to: &Route, cx: &App) -> bool {
    let kept = |path: &str| {
        cx.global::<Router>()
            .kept
            .iter()
            .any(|pattern| pattern.matches(path).is_some())
    };
    !keys::is_another_page(&from.path, &to.path) && kept(&from.path) && kept(&to.path)
}

/// Va à cette adresse SANS sortie : la page quittée part d'un coup (une arrivée couverte par un
/// rideau — l'ouverture d'un profil de `comptes`).
pub fn navigate_without_exit(route: impl Into<Route>, cx: &mut App) {
    navigate(route, cx);
    cx.global_mut::<Router>().no_exit = true;
}

/// Remplace l'adresse SANS sortie (voir `navigate_without_exit`).
pub fn replace_without_exit(route: impl Into<Route>, cx: &mut App) {
    replace(route, cx);
    cx.global_mut::<Router>().no_exit = true;
}

/// La coquille : la dernière navigation part-elle sans sortie ? (Lu une fois.)
pub fn take_no_exit(cx: &mut App) -> bool {
    std::mem::take(&mut cx.global_mut::<Router>().no_exit)
}
