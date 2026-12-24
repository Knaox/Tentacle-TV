//! Octave : la musique — ses pages, l'écoute, la file, son hors ligne, le partage, l'import.
//!
//! Session `octave` (vague 4). Une vue seulement : toute donnée et toute règle passent par
//! `tentacle-client` (`ask(Intent) → Answer`). Le seul natif est l'écoute (`audio/`, libmpv sans
//! vidéo, par la liaison du lecteur).

mod audio;
mod components;
mod data;
/// Le lancement en Octave (« Au démarrage, ouvrir ») : la coquille demande où arriver et note chaque page.
pub mod launch;
mod paths;
mod player;
mod prepare;
pub use prepare::before_window;
mod shell;
mod theme;
mod views;

use gpui::AppContext;
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::route::{self, Chrome};

/// Branche la crate dans l'app (routes, raccourcis, globaux) : appelée une fois par le binaire.
pub fn init(cx: &mut gpui::App) {
    for pattern in ["/octave", "/octave/*"] {
        route::register_with(cx, pattern, Chrome::Shell, |route, _, window, cx| {
            let route = route.clone();
            cx.new(|cx| shell::OctavePage::new(&route, window, cx)).into()
        });
    }
    // Une page visée demande ce qu'il lui faut avant le clic.
    views::install_prepares(cx);
    // Octave se prépare au repos, et dit si la séance a de la musique (F-8, D-15).
    prepare::install(cx);
    // Ce qu'Octave offre (en ligne : tout ; hors ligne : la copie de ce qui est gardé), dit par le moteur.
    data::scope::install(cx);
    // La tenue à jour des playlists gardées part au lancement (le moteur la tient), pas à l'ouverture d'Octave.
    data::offline_sync::install(cx);
    // Ses vues dans la colonne de l'app, avant même la première page d'Octave (ses playlists y viennent ensuite).
    shell::rail::publish(&[], cx);
    // La vitrine des cartes, pour un banc (`/dev/octave`, comme `/dev/kit`).
    shell::install_showcase(cx);
    // La bascule de la barre de Tentacle, seulement avec de la musique : on change seulement de PAGE (Octave
    // s'allume en s'ouvrant).
    bar::provide_when(cx, BarAction::Octave, prepare::switch_shown, |_, _, cx| {
        route::navigate(paths::HOME, cx)
    });
}
