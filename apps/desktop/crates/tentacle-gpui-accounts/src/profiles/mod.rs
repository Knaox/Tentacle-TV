//! « Qui regarde ? » et le code PIN — les profils de la Famille avec un serveur
//! (`family/pickerProfiles`, `family/pickProfile`), les comptes de l'appareil en direct
//! (`accounts/directState`, `accounts/directOpen`).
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
mod refusal;
mod screen;
mod stay;
mod strips;
mod switch;

mod unreachable;
mod view;

use gpui::{App, AppContext};
use tentacle_client::{OpeningQuestion, SessionMode};
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::{engine, first_screen, session};

pub use model::stop_color;
pub use ops::Mode;
pub use screen::WhoIsWatching;

/// L'adresse de l'écran (interne : le web n'a pas de route pour lui).
pub const PATH: &str = "/who-is-watching";
/// À l'ouverture de l'app : le miroir d'abord, le serveur en fond.
const AT_LAUNCH: &str = "/who-is-watching?from=launch";
/// Après une connexion : le serveur seul (K-17).
const AT_SIGN_IN: &str = "/who-is-watching?from=signin";
/// L'app ouverte d'après le miroir, puis le serveur qui impose la question (K-17).
const AT_LATE: &str = "/who-is-watching?from=late";

/// Ce processus vient d'ouvrir un profil lui-même (ou continue hors ligne) : la question de
/// l'ouverture a sa réponse.
pub fn opened_in_this_process() {
    launch::settle();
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
/// par une connexion (K-17), jamais par le choix d'un profil : le moteur dit si la question se
/// pose pour elle et où lire sa réponse (`launch.rs`). L'écran demande alors au moteur ce qu'il
/// en est — avec un serveur : s'il le propose et que l'appareil n'a pas choisi « Ne plus
/// proposer » ; en direct : dès deux comptes — et montre son anneau d'attente d'ici là.
pub fn decide_at_launch(cx: &mut App) {
    if session::view(cx).is_none() || !engine::is_installed(cx) {
        return;
    }
    let address = match launch::take_question() {
        OpeningQuestion::None => return,
        // L-7 (« au démarrage, aucun temps de chargement ») : quand le moteur répond D'UN TRAIT et que la
        // question ne se pose pas, l'app reste sur sa page — ni « Chargement des profils… », ni transition
        // vers l'accueil (≈ 200 ms à chaque lancement, mesuré). Sinon, l'écran comme avant.
        OpeningQuestion::MirrorFirst => match quick::asked_now(mode_of(cx), cx) {
            Some(false) => {
                // Ce que l'écran faisait de la liste gardée qui ne pose pas la question (`entry.rs`).
                launch::watch_late(mode_of(cx), cx);
                return;
            }
            _ => AT_LAUNCH,
        },
        OpeningQuestion::ServerOnly => AT_SIGN_IN,
    };
    let current = route::current(cx);
    if current.path != PATH {
        launch::keep_return(current.address());
    }
    route::replace(address, cx);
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
            Some("launch") => entry::Entry::Mirror,
            Some("signin") => entry::Entry::Server,
            // La liste fraîche qui a imposé la question ; perdue (adresse rejouée) : le serveur.
            Some("late") => launch::take_fresh().map_or(entry::Entry::Server, entry::Entry::Fresh),
            _ => entry::Entry::Switch,
        };
        let mode = mode_of(cx);
        crate::auth::enter_gate(cx);
        cx.new(|cx| WhoIsWatching::new(mode, entry, window, cx)).into()
    });
}
