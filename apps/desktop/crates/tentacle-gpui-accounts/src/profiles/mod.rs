//! « Qui regarde ? » et le code PIN — les profils de la Famille avec un serveur, les comptes de
//! l'appareil en direct : la même vue et les mêmes gestes du moteur (`family/who…`).
//!
//! Sur le web c'est une PORTE (rendue à la place de l'app, sans route) ; ici l'adresse interne
//! `/who-is-watching` (seule dans la fenêtre), `?from=launch` à l'ouverture de l'app.
mod avatar;
mod clock;
mod column;
mod curtain;
mod dev;
mod entry;
mod exits;
mod face;
mod fallback;
mod foreground;
mod keys;
pub(crate) mod launch;
mod letter;
mod model;
mod motion;
pub(crate) mod octave_slot;
pub mod offer;
mod opening;
mod ops;
mod pin_pad;
mod portrait;
mod quick;
mod screen;
mod stay;
mod strips;
mod switch;

mod unreachable;
mod view;

use gpui::{App, AppContext};
use tentacle_client::SessionMode;
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::{engine, first_screen, session};

pub use model::stop_color;
pub use screen::WhoIsWatching;

/// L'adresse de l'écran (interne : le web n'a pas de route pour lui).
pub const PATH: &str = "/who-is-watching";
/// À l'ouverture d'une session : le moteur dit si la question se pose.
const AT_LAUNCH: &str = "/who-is-watching?from=launch";
/// L'app ouverte d'après le miroir, puis le serveur qui impose la question (K-17).
const AT_LATE: &str = "/who-is-watching?from=late";

/// Le mode de la session : la Famille d'un serveur, ou les comptes de l'appareil en direct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Server,
    Direct,
}

/// Le mode de la session courante (sans session : les comptes de l'appareil, en direct).
fn mode_of(cx: &App) -> Mode {
    match session::view(cx) {
        Some(view) if view.mode == SessionMode::Server => Mode::Server,
        _ => Mode::Direct,
    }
}

/// Là où mener après l'écran (l'adresse d'avant la question, sinon l'accueil).
pub(crate) fn return_address() -> String {
    launch::return_address()
}

/// « Qui regarde ? » peut encore s'imposer (l'attente bornée de l'ouverture) : les fenêtres du
/// démarrage attendent ; et tant que l'ouverture se joue.
pub fn opening_pending() -> bool {
    launch::pending() || first_screen::opening_plays()
}

/// « Qui regarde ? » À L'OUVERTURE d'une session — relue du lancement précédent, ou ouverte ici
/// par une connexion (K-17), jamais par le choix d'un profil : le MOTEUR dit si la question se
/// pose pour elle, une fois. L'écran montre son anneau d'attente seulement si le serveur doit répondre.
pub fn decide_at_launch(cx: &mut App) {
    let current = route::current(cx);
    if session::view(cx).is_none() || !engine::is_installed(cx) || current.path == PATH {
        return;
    }
    // L-7 (« au démarrage, aucun temps de chargement ») : quand le moteur répond D'UN TRAIT et que la
    // question ne se pose pas, l'app reste sur sa page — ni « Chargement des profils… », ni transition
    // vers l'accueil (≈ 200 ms à chaque lancement, mesuré). Sinon, l'écran comme avant.
    if let Some(opening) = quick::known_now(cx).filter(|opening| !opening.asks) {
        if opening.follow {
            launch::watch_late(cx);
        }
        return;
    }
    launch::keep_return(current.address());
    route::replace(AT_LAUNCH, cx);
}

/// « Changer de profil » ou le rideau d'arrivée couvrent l'app.
/// Le rideau d'arrivée d'un profil couvre l'app.
pub fn curtain_down(cx: &App) -> bool {
    curtain::is_down(cx)
}

pub fn switch_is_open(cx: &App) -> bool {
    switch::is_open(cx) || curtain::is_down(cx)
}

pub use switch::open as open_switch;

pub fn register(cx: &mut App) {
    curtain::install(cx);
    offer::install(cx);
    // L'offre (et la photo du sujet) relue au retour de l'app au premier plan.
    foreground::install(cx);
    fallback::install(cx);
    switch::install(cx);
    dev::register(cx);
    // L'ouverture attend que l'on sache si la question se pose ; les fenêtres du démarrage, qu'elle soit arrivée.
    first_screen::doubt_while(launch::pending);
    first_screen::on_landed(offer::reconsider);
    route::register_with(cx, PATH, Chrome::Bare, |route, _, window, cx| {
        let entry = match route.query_value("from") {
            Some("launch") => entry::Entry::Launch,
            // La liste fraîche qui a imposé la question ; perdue (adresse rejouée) : elle se relit.
            Some("late") => launch::take_fresh().map_or(entry::Entry::Launch, entry::Entry::Fresh),
            _ => entry::Entry::Switch,
        };
        let mode = mode_of(cx);
        crate::auth::enter_gate(cx);
        cx.new(|cx| WhoIsWatching::new(mode, entry, window, cx)).into()
    });
}
