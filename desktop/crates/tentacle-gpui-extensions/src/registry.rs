//! Le REGISTRE des pages d'extension : ce que le moteur dit des pages que la navigation montre sur
//! le bureau (`viewPages`), relu à chaque changement de session. Chaque page reçoit sa ROUTE — le
//! chemin que SON extension déclare (`navItems`), jamais un chemin écrit ici — et la prise
//! `extension.page` la monte dans le cadre d'un hôte. Aucun nom, aucun identifiant d'extension :
//! tout vient de la réponse du moteur.
//!
//! Sans serveur, sans la capacité `plugins.views` ou sans extension : aucune page, aucune route,
//! aucune erreur.
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_client::ViewPage;
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::session::{self, SessionStatus};
use tentacle_gpui_kit::{engine, outlet};

use crate::ask::{self, ViewAddress};
use crate::host::PageHost;
use crate::stack::StackKind;
use crate::{cache, media, nav, sheet};

/// Une liste plus jeune que cela n'est pas redemandée par un simple survol.
const FRESH: Duration = Duration::from_secs(30);

/// Le nom de la prise que les hôtes montent (`kit::outlet`).
pub const OUTLET: &str = "extension.page";

#[derive(Default)]
struct Pages {
    list: Vec<ViewPage>,
    /// Le moteur a répondu pour CETTE session (la liste, même vide, fait foi).
    settled: bool,
    /// La session de la liste (compte et serveur) ; une réponse d'une autre est jetée.
    session: Option<String>,
    asked_at: Option<Instant>,
    serial: u64,
}

impl Global for Pages {}

/// Ce que les hôtes de page observent : le registre a changé.
pub struct Changed;

struct Tick(Entity<Changed>);

impl Global for Tick {}

fn tick(cx: &mut App) -> Entity<Changed> {
    if let Some(tick) = cx.try_global::<Tick>() {
        return tick.0.clone();
    }
    let tick = cx.new(|_| Changed);
    cx.set_global(Tick(tick.clone()));
    tick
}

/// La vue se réveille quand le registre change.
pub fn observe<V: 'static>(
    cx: &mut Context<V>,
    mut on_change: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    let tick = tick(cx);
    cx.observe(&tick, move |view, _, cx| on_change(view, cx))
}

pub(crate) fn init(cx: &mut App) {
    cx.set_global(Pages::default());
    session::observe_app(cx, on_session);
    outlet::provide(cx, OUTLET, |nav, _, cx| {
        // Une page inconnue d'un registre ÉTABLI : rien à monter (l'hôte n'affiche rien).
        if settled(cx) && address_of(nav, cx).is_none() {
            return None;
        }
        let nav = nav.to_owned();
        Some(cx.new(|cx| PageHost::new(nav, StackKind::Embedded, cx)).into())
    });
}

/// Le compte et le serveur de la session (les extensions vivent sur un serveur Tentacle).
fn session_key(cx: &App) -> Option<String> {
    match session::status(cx) {
        SessionStatus::SignedIn(view) => Some(format!("{}\u{1}{}", view.user_id, view.server_url)),
        _ => None,
    }
}

fn on_session(cx: &mut App) {
    let now = session_key(cx);
    if cx.global::<Pages>().session == now {
        return;
    }
    // Un autre compte : ses vues, ses images, ses feuilles ne valent plus.
    sheet::close_all(cx);
    cache::clear(cx);
    media::sources::forget(cx);
    let pages = cx.global_mut::<Pages>();
    pages.session = now.clone();
    pages.list.clear();
    pages.settled = now.is_none();
    pages.asked_at = None;
    pages.serial += 1;
    nav::show(cx, &[]);
    let tick = tick(cx);
    cx.notify(tick.entity_id());
    if now.is_some() {
        refresh(cx);
    }
}

/// Redemande la liste au moteur (une seule demande à la fois compte : la dernière).
pub fn refresh(cx: &mut App) {
    if !engine::is_installed(cx) || session_key(cx).is_none() {
        return;
    }
    let pages = cx.global_mut::<Pages>();
    pages.serial += 1;
    pages.asked_at = Some(Instant::now());
    let serial = pages.serial;
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let answer = ask::pages(client.clone()).await;
        // Les entrées APRÈS les pages : le moteur les tire de ce qu'il vient de lire.
        let entries = ask::nav(&client).await.unwrap_or_default();
        cx.update(|cx| {
            if settle(cx, serial, answer.unwrap_or_default()) {
                nav::show(cx, &entries);
            }
        });
    })
    .detach();
}

/// Redemande la liste si elle a vieilli (un survol de la navigation, l'ouverture d'une page).
pub fn refresh_if_stale(cx: &mut App) {
    let stale = cx
        .global::<Pages>()
        .asked_at
        .is_none_or(|asked| asked.elapsed() > FRESH);
    if stale {
        refresh(cx);
    }
}

/// Range la liste lue ; faux si une demande plus récente l'a dépassée.
fn settle(cx: &mut App, serial: u64, list: Vec<ViewPage>) -> bool {
    if cx.global::<Pages>().serial != serial {
        return false;
    }
    let known: Vec<String> = cx.global::<Pages>().list.iter().map(|page| page.nav.clone()).collect();
    for page in list.iter().filter(|page| !page.admin) {
        // La route de la page : SON chemin, sous la barre du haut. Une page d'administration se
        // monte dans le cadre de l'administration (par la prise), jamais ici.
        route::register(cx, &page.nav, |route, _, _, cx| {
            let nav = route.address();
            cx.new(|cx| PageHost::new(nav, StackKind::Page, cx)).into()
        });
    }
    // Lancée SUR une page d'extension : sa route vient de naître, la coquille la remonte.
    let current = route::current(cx);
    let arrived = list
        .iter()
        .any(|page| !page.admin && page.nav == current.path && !known.contains(&page.nav));
    let pages = cx.global_mut::<Pages>();
    pages.list = list;
    pages.settled = true;
    let tick = tick(cx);
    cx.notify(tick.entity_id());
    if arrived {
        route::replace(current, cx);
    }
    true
}

/// Le registre a-t-il la réponse du moteur pour cette session ?
pub fn settled(cx: &App) -> bool {
    cx.try_global::<Pages>().is_none_or(|pages| pages.settled)
}

/// La vue qui sert ce `nav` (sa requête, s'il en porte une, est l'état initial de la vue).
pub fn address_of(nav: &str, cx: &App) -> Option<ViewAddress> {
    let route = Route::parse(nav);
    let pages = cx.try_global::<Pages>()?;
    let page = pages.list.iter().find(|page| page.nav == route.path)?;
    Some(ViewAddress {
        plugin_id: page.plugin_id.clone(),
        path: page.view.clone(),
        state: route.query.into_iter().collect(),
    })
}
