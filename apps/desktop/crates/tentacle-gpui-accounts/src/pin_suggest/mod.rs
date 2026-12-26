//! L'HÔTE de la proposition du code PIN à la connexion (K-18, `FamilyPinStartup.tsx`) : « Action
//! recommandée : posez votre code PIN », pour le propriétaire ou un membre d'une famille dont le
//! profil n'a pas de code — y compris une famille que l'administrateur vient de créer pour lui.
//! La DEUXIÈME fenêtre du démarrage (l'ordre est au moteur : `startup.rs`) : après « Qui regarde ? », avant l'affiche
//! d'invitation, les nouveautés et la galerie.
//!
//! Le MOTEUR décide de tout : quand lire et quand se taire (`pin_startup_step`), qui la voit
//! (`pinProposal` : la Famille et les rappels du COMPTE), ce que fait chaque réponse
//! (`pin_startup_effect`), et le délai de calme. Une fois par session de compte : « Plus tard »
//! la tait jusqu'à la connexion suivante, « Ne plus afficher » la masque pour le compte, sur tous
//! ses appareils (`pinProposalDismiss`).
mod view;

use std::time::Duration;

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_client::{
    FamilyAnswer, FamilyIntent, FamilyServerAnswer, FamilyServerIntent, PIN_STARTUP_SETTLE_MS, PinStartupScene,
    PinStartupStep, pin_startup_proposes, pin_startup_step,
};
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::{engine, route, session};

#[derive(Default)]
struct Host {
    /// Les sessions de compte pour lesquelles la proposition a tranché, dans cette connexion.
    settled: Vec<String>,
    asking: bool,
    /// La proposition, ou la fenêtre du code qu'elle a ouverte, est à l'écran.
    open: bool,
}

impl Global for Host {}

struct Watcher {
    _session: Subscription,
    _route: Subscription,
}

struct WatcherHandle(#[allow(dead_code)] Entity<Watcher>);

impl Global for WatcherHandle {}

pub fn install(cx: &mut App) {
    cx.set_global(Host::default());
    let watcher = cx.new(|cx: &mut Context<Watcher>| Watcher {
        _session: session::observe(cx, |_, cx| {
            // Déconnecté : la prochaine connexion la reproposera (« à la connexion »).
            if session::view(cx).is_none() {
                cx.global_mut::<Host>().settled.clear();
            }
            cx.defer(consider);
        }),
        _route: route::observe(cx, |_, cx| cx.defer(consider)),
    });
    cx.set_global(WatcherHandle(watcher));
}

/// Ce que l'hôte constate (`PinStartupScene`) ; la règle est au moteur.
fn scene(cx: &App) -> PinStartupScene {
    let user = session::view(cx).map(|view| view.user_id);
    let host = cx.try_global::<Host>();
    let path = route::current(cx).path;
    PinStartupScene {
        signed_in: user.is_some(),
        settled: user
            .as_ref()
            .is_some_and(|user| host.is_some_and(|host| host.settled.contains(user))),
        offline: tentacle_gpui_kit::connectivity::offline(cx),
        // `/trailer` : le lecteur des bandes-annonces (M-11), un lecteur aussi.
        entry_screen: crate::guard::is_public(&path)
            || path.starts_with("/watch")
            || path.starts_with("/trailer")
            || path.starts_with("/pair"),
        covered: modal::is_open(cx) || crate::profiles::switch_is_open(cx) || crate::profiles::opening_pending(),
    }
}

/// La proposition a tranché pour la session en cours (rien à montrer, ou refermée) : ce qui passe
/// après elle (l'affiche d'invitation, les nouveautés) peut se montrer.
pub fn decided(cx: &App) -> bool {
    let Some(host) = cx.try_global::<Host>() else {
        return true;
    };
    !host.open && !host.asking && pin_startup_step(&scene(cx)) == PinStartupStep::Done
}

/// Tranche pour ce compte, puis ce qui attendait se repose la question.
fn settle(user: String, cx: &mut App) {
    let host = cx.global_mut::<Host>();
    host.asking = false;
    if !host.settled.contains(&user) {
        host.settled.push(user);
    }
    crate::whats_new::consider(cx);
}

pub fn consider(cx: &mut App) {
    let Some(host) = cx.try_global::<Host>() else { return };
    if host.asking || host.open || pin_startup_step(&scene(cx)) != PinStartupStep::Read {
        return;
    }
    let Some(user) = session::view(cx).map(|view| view.user_id) else {
        return;
    };
    cx.global_mut::<Host>().asking = true;
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let intent = FamilyIntent::Server(Box::new(FamilyServerIntent::PinProposal));
        let read = match client.ask(intent).await {
            Ok(FamilyAnswer::Server(FamilyServerAnswer::PinProposal(reminder))) => Some(reminder),
            _ => None,
        };
        if !pin_startup_proposes(read.as_ref()) {
            cx.update(|cx| settle(user, cx));
            return;
        }
        // Le calme avant de paraître : l'app s'installe, le rideau d'un profil se lève.
        cx.background_executor()
            .timer(Duration::from_millis(PIN_STARTUP_SETTLE_MS))
            .await;
        cx.update(|cx| {
            cx.global_mut::<Host>().asking = false;
            let same = session::view(cx).is_some_and(|view| view.user_id == user);
            // Plus le même compte, ou autre chose à l'écran : la question se reposera.
            if !same || pin_startup_step(&scene(cx)) != PinStartupStep::Read {
                return;
            }
            let host = cx.global_mut::<Host>();
            host.open = true;
            host.settled.push(user);
            view::open(cx);
        });
    })
    .detach();
}

/// La proposition (ou la fenêtre du code qu'elle a ouverte) s'est refermée.
fn closed(cx: &mut App) {
    if cx.has_global::<Host>() {
        cx.global_mut::<Host>().open = false;
    }
    crate::whats_new::consider(cx);
}

/// « Ne plus afficher » : le rappel masqué pour le COMPTE (le moteur connaît sa clé).
fn dismiss_for_account(cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let intent = FamilyIntent::Server(Box::new(FamilyServerIntent::PinProposalDismiss));
        let _ = client.ask(intent).await;
    })
    .detach();
}
