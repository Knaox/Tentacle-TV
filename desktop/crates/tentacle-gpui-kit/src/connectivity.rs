//! LA CONNECTIVITÉ vue par les écrans — `useConnectivity` / `useOfflineMode` de la référence
//! (`apps/web/src/offline/`). Le moteur sonde le serveur et décide (`connectivity/` de
//! `tentacle-core` : hystérésis, mode manuel gardé dans `tentacle_offline_manual`, la cause en
//! mots) ; ici, l'image de sa vue, tenue à jour par ses évènements, et les trois gestes : passer
//! hors ligne à la main, revenir en ligne, réessayer.
//!
//! Le bureau a le hors ligne (`supportsDownloads()`) : hors ligne de lui-même ou à la main, l'app
//! passe en MODE HORS LIGNE (`useOfflineMode`) — jamais un voile.
use std::rc::Rc;

use gpui::{App, Context, Global, Subscription};
use tentacle_client::{
    ConnectivityAnswer, ConnectivityEvent, ConnectivityIntent, ConnectivityView, Event, OfflineConnectivityState,
};

use crate::engine;

/// La cadence en ligne du bureau (`ONLINE_PROBE_INTERVAL_DESKTOP_MS`).
const DESKTOP_ONLINE_INTERVAL_MS: u64 = 90_000;

/// Le retour au compte de l'appareil, fourni par la zone des profils (vrai s'il a eu lieu).
type AccountReturn = Rc<dyn Fn(&mut App) -> bool>;

#[derive(Default)]
struct Connectivity {
    /// Le retour au COMPTE de l'appareil SANS le serveur (`returnToAccount`), fourni par la zone
    /// des profils : le repli d'une session de profil qui perd le réseau (`offlineSessionFallback`).
    account_return: Option<AccountReturn>,
    /// Une séance de profil vient d'être rendue au compte (`ACCOUNT_FALLBACK_NOTICE_KEY`) : le message
    /// de passage le dit ; oublié au retour en ligne.
    fell_back: bool,
    view: Option<ConnectivityView>,
    /// Le nombre de passages « hors ligne de lui-même » (`nextConnectivityEpisode`) : chaque
    /// nouvelle bascule est une nouvelle occasion de le dire.
    episode: u64,
}

impl Global for Connectivity {}

/// Démarre le sondeur du moteur (une fois, par la coquille, le moteur posé) et suit sa vue.
pub fn install(cx: &mut App) {
    cx.default_global::<Connectivity>();
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    let mut events = client.events();
    cx.spawn(async move |cx| {
        let start = ConnectivityIntent::Start {
            online_interval_ms: Some(DESKTOP_ONLINE_INTERVAL_MS),
        };
        if let Ok(ConnectivityAnswer::Start(view)) = client.ask(start).await {
            cx.update(|cx| set_view(*view, cx));
        }
        while let Some(event) = events.next().await {
            if let Event::Connectivity(ConnectivityEvent::Changed { view }) = event {
                cx.update(|cx| set_view(*view, cx));
            }
        }
    })
    .detach();
}

fn set_view(view: ConnectivityView, cx: &mut App) {
    let state = cx.default_global::<Connectivity>();
    let was_auto = state
        .view
        .as_ref()
        .is_some_and(|view| view.state == OfflineConnectivityState::OfflineAuto);
    if !was_auto && view.state == OfflineConnectivityState::OfflineAuto {
        state.episode += 1;
    }
    log::info!(
        "[connectivité] {:?} (manuel : {}, cause : {:?})",
        view.state,
        view.manual,
        view.reason
    );
    if view.state == OfflineConnectivityState::Online {
        state.fell_back = false;
    }
    state.view = Some(view);
}

/// La vue du moteur ; `None` tant qu'il n'a pas répondu (« checking » : tenu pour en ligne).
pub fn view(cx: &App) -> Option<ConnectivityView> {
    cx.try_global::<Connectivity>().and_then(|state| state.view.clone())
}

fn state(cx: &App) -> OfflineConnectivityState {
    view(cx).map_or(OfflineConnectivityState::Checking, |view| view.state)
}

/// Le MODE HORS LIGNE (`useOfflineMode`) : hors ligne de lui-même OU à la main.
pub fn offline(cx: &App) -> bool {
    matches!(
        state(cx),
        OfflineConnectivityState::OfflineAuto | OfflineConnectivityState::OfflineManual
    )
}

/// Hors ligne À LA MAIN (`offline-manual`).
pub fn manual(cx: &App) -> bool {
    state(cx) == OfflineConnectivityState::OfflineManual
}

/// Hors ligne de lui-même (`offline-auto`), et le numéro de ce passage.
pub fn auto_episode(cx: &App) -> Option<u64> {
    (state(cx) == OfflineConnectivityState::OfflineAuto)
        .then(|| cx.try_global::<Connectivity>().map_or(0, |state| state.episode))
}

/// Le mode hors ligne manuel (`setManualOffline`) : la vue suit par l'évènement du moteur.
pub fn set_manual(on: bool, cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = client.ask(ConnectivityIntent::SetManual { on }).await;
    })
    .detach();
}

/// « Réessayer » (`probeNow(true)`) : une sonde complète tout de suite.
pub fn retry(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        if let Ok(ConnectivityAnswer::Probe(view)) = client.ask(ConnectivityIntent::Probe).await {
            cx.update(|cx| set_view(*view, cx));
        }
    })
    .detach();
}

/// La connectivité change (garder l'abonnement dans la vue).
pub fn observe<V: 'static>(
    cx: &mut Context<V>,
    mut on_change: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    cx.observe_global::<Connectivity>(move |view, cx| on_change(view, cx))
}

/// La même chose hors d'une vue (la coquille : gardes de route, repli d'un profil).
pub fn on_change(cx: &mut App, mut on_change: impl FnMut(&mut App) + 'static) -> Subscription {
    cx.observe_global::<Connectivity>(move |cx| on_change(cx))
}

/// La zone des profils fournit le retour au compte SANS serveur (vrai s'il a eu lieu).
pub fn provide_account_return(cx: &mut App, handler: impl Fn(&mut App) -> bool + 'static) {
    cx.default_global::<Connectivity>().account_return = Some(Rc::new(handler));
}

/// Le compte de l'appareil peut-il être rendu sans le serveur (`accountRestorable`) ?
pub fn account_return_available(cx: &App) -> bool {
    cx.try_global::<Connectivity>()
        .is_some_and(|state| state.account_return.is_some())
}

/// Rend la session au compte de l'appareil ; faux si rien n'est fourni ou si le retour échoue.
pub fn return_to_account(cx: &mut App) -> bool {
    let handler = cx
        .try_global::<Connectivity>()
        .and_then(|state| state.account_return.clone());
    let returned = handler.is_some_and(|handler| handler(cx));
    if returned {
        cx.default_global::<Connectivity>().fell_back = true;
    }
    log::info!(
        "[connectivité] retour au compte de l'appareil : {}",
        if returned { "fait" } else { "rien à rendre" }
    );
    returned
}

/// La séance d'un profil a-t-elle été rendue au compte depuis le passage hors ligne ?
pub fn fell_back(cx: &App) -> bool {
    cx.try_global::<Connectivity>().is_some_and(|state| state.fell_back)
}
