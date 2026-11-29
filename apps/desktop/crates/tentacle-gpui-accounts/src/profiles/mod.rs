//! « Qui regarde ? » et le code PIN — les profils de la Famille avec un serveur
//! (`family/pickerProfiles`, `family/pickProfile`), les comptes de l'appareil en direct
//! (`accounts/directState`, `accounts/directOpen`).
//!
//! Sur le web c'est une PORTE (rendue à la place de l'app, sans route) ; ici l'adresse interne
//! `/who-is-watching` (seule dans la fenêtre), `?from=launch` à l'ouverture de l'app.
mod avatar;
mod clock;
mod curtain;
mod exits;
mod face;
mod fallback;
mod keys;
mod model;
mod motion;
pub(crate) mod octave_slot;
pub mod offer;
mod opening;
mod ops;
mod pin_pad;
mod screen;
mod stay;
mod switch;
mod tile;
mod unreachable;
mod view;

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, AppContext};
use tentacle_client::SessionMode;
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::{engine, session};

pub use model::stop_color;
pub use ops::Mode;
pub use screen::WhoIsWatching;

/// L'adresse de l'écran (interne : le web n'a pas de route pour lui).
pub const PATH: &str = "/who-is-watching";
const AT_LAUNCH: &str = "/who-is-watching?from=launch";

/// La question de l'ouverture se pose UNE fois par processus.
static DECIDED: AtomicBool = AtomicBool::new(false);

/// Ce processus vient d'ouvrir une session lui-même (connexion, choix d'un profil) : la question
/// de l'ouverture ne se pose plus.
pub fn opened_in_this_process() {
    DECIDED.store(true, Ordering::Relaxed);
}

/// Le mode de la session courante (sans session : les comptes de l'appareil, en direct).
fn mode_of(cx: &App) -> Mode {
    match session::view(cx) {
        Some(view) if view.mode == SessionMode::Server => Mode::Server,
        _ => Mode::Direct,
    }
}

thread_local! {
    /// Où l'on allait quand la question de l'ouverture s'est posée.
    static RETURN_TO: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Là où mener après l'écran (l'adresse d'avant la question, sinon l'accueil).
pub(crate) fn return_address() -> String {
    RETURN_TO
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_else(|| "/".to_owned())
}

/// « Qui regarde ? » À L'OUVERTURE : une session relue du lancement précédent (jamais une session
/// que ce processus a ouverte) mène à l'écran, qui demande au moteur si la question se pose —
/// avec un serveur : s'il le propose et que l'appareil n'a pas choisi « Ne plus proposer » ; en
/// direct : dès deux comptes — et montre son anneau d'attente d'ici là (`LaunchSplash`).
pub fn decide_at_launch(cx: &mut App) {
    if session::view(cx).is_none() || !engine::is_installed(cx) || DECIDED.swap(true, Ordering::Relaxed) {
        return;
    }
    let current = route::current(cx);
    if current.path != PATH {
        RETURN_TO.with(|slot| *slot.borrow_mut() = Some(current.address()));
    }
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
    fallback::install(cx);
    switch::install(cx);
    route::register_with(cx, PATH, Chrome::Bare, |route, _, window, cx| {
        let at_launch = route.query_value("from") == Some("launch");
        let mode = mode_of(cx);
        cx.new(|cx| WhoIsWatching::new(mode, at_launch, window, cx)).into()
    });
}
