//! Le REGISTRE des pages d'extension : ce que le moteur dit des pages que la navigation montre sur
//! le bureau (`viewPages`), relu à chaque changement de session. Chaque page reçoit sa ROUTE — le
//! chemin que SON extension déclare (`navItems`), jamais un chemin écrit ici — et la prise
//! `extension.page` la monte dans le cadre d'un hôte. Aucun nom, aucun identifiant d'extension :
//! tout vient de la réponse du moteur.
//!
//! Sans serveur, sans la capacité `plugins.views` ou sans extension : aucune page, aucune route,
//! aucune erreur.
//!
//! Au lancement, la liste que l'appareil a gardée (`viewPagesKept`) se montre d'abord : ses pages s'ouvrent sans
//! attendre que le serveur ait répondu ; sa réponse la confirme ou la remplace.
//!
//! G-3 (29/11) : une lecture REFUSÉE (serveur qui redémarre) n'est jamais une liste vide qui fait
//! foi — l'ancienne liste reste, la lecture se redemande d'elle-même ; la liste se relit quand les
//! extensions changent (action `extensions::Refresh`, comme `refreshPlugins()` de CEF) ; et la
//! prise, pour une page inconnue d'une liste qui n'est pas fraîche, RELIT avant de conclure.
use std::time::Instant;

use gpui::{Action, App, AppContext, Context, Entity, Global, Subscription};
use serde::Deserialize;
use tentacle_client::ViewPage;
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::session::{self, SessionStatus};
use tentacle_gpui_kit::{engine, outlet};

use crate::ask::{self, ViewAddress};
use crate::host::PageHost;
use crate::registry_state::{ListState, Mount};
use crate::stack::StackKind;
use crate::{address, cache, media, nav, sheet, slots, warm};

/// Relire la liste des pages (une extension installée, allumée, éteinte, mise à jour, retirée ;
/// le serveur revenu) — l'administration la lance sans dépendre de cette crate.
#[derive(Clone, PartialEq, Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = extensions)]
pub struct Refresh;

/// Le nom de la prise que les hôtes montent (`kit::outlet`).
pub const OUTLET: &str = "extension.page";

#[derive(Default)]
struct Pages {
    list: Vec<ViewPage>,
    /// La session de la liste (compte et serveur) ; une réponse d'une autre est jetée.
    session: Option<String>,
    /// Où en est la lecture (`registry_state`, règles pures).
    state: ListState,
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
    cx.on_action(|_: &Refresh, cx| refresh(cx));
    outlet::provide(cx, OUTLET, |nav, _, cx| {
        // Une page inconnue d'un registre ÉTABLI et FRAIS : rien à monter (l'hôte n'affiche rien).
        // D'une liste plus vieille (ou refusée), on relit d'abord : l'hôte attend la réponse.
        let (known, signed_in) = (address_of(nav, cx).is_some(), session_key(cx).is_some());
        match cx.global::<Pages>().state.mount(known, signed_in, Instant::now()) {
            Mount::Nothing => return None,
            Mount::RefreshThenHost => refresh(cx),
            Mount::Host => {}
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
    slots::forget(cx);
    warm::forget();
    let pages = cx.global_mut::<Pages>();
    pages.session = now.clone();
    pages.list.clear();
    pages.state.reset(now.is_some());
    nav::show(cx, &[]);
    let tick = tick(cx);
    cx.notify(tick.entity_id());
    if now.is_some() {
        recall(cx);
        refresh(cx);
    }
}

/// Les pages gardées sur l'appareil, le temps que le serveur dise les siennes.
fn recall(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let (client, session) = (engine::client(cx), cx.global::<Pages>().session.clone());
    cx.spawn(async move |cx| {
        let Some(kept) = ask::kept_pages(&client).await else {
            return;
        };
        cx.update(|cx| {
            // Le serveur a répondu entre-temps, ou un autre compte est là : sa liste l'emporte.
            let pages = cx.global::<Pages>();
            if pages.state.settled || pages.session != session || kept.pages.is_empty() {
                return;
            }
            crate::trace::mark("pages", "", "gardées");
            post(cx, kept.pages);
            nav::show(cx, &kept.nav);
        });
    })
    .detach();
}

/// Redemande la liste au moteur (une seule demande à la fois compte : la dernière).
pub fn refresh(cx: &mut App) {
    if !engine::is_installed(cx) || session_key(cx).is_none() {
        return;
    }
    let serial = cx.global_mut::<Pages>().state.ask(Instant::now());
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let Ok(list) = ask::pages(client.clone()).await else {
            let retry = cx.update(|cx| refused(cx, serial));
            if let Some(delay) = retry {
                cx.background_executor().timer(delay).await;
                cx.update(|cx| {
                    // Personne n'a relu depuis (même session, aucune demande plus récente).
                    if cx.global::<Pages>().state.serial == serial {
                        refresh(cx);
                    }
                });
            }
            return;
        };
        // Les entrées APRÈS les pages : le moteur les tire de ce qu'il vient de lire.
        let entries = ask::nav(&client).await.unwrap_or_default();
        cx.update(|cx| {
            if settle(cx, serial, list) {
                crate::trace::mark("pages", "", "dites");
                nav::show(cx, &entries);
                slots::refresh(cx);
                warm::at_launch(cx);
            }
        });
    })
    .detach();
}

/// Une lecture refusée : la liste d'avant reste (jamais une liste vide qui ferait foi), elle est à
/// relire ; rend le délai de la relance (aucune si une demande plus récente l'a dépassée).
fn refused(cx: &mut App, serial: u64) -> Option<std::time::Duration> {
    let delay = cx.global_mut::<Pages>().state.refuse(serial)?;
    let tick = tick(cx);
    cx.notify(tick.entity_id());
    Some(delay)
}

/// Redemande la liste si elle a vieilli (un survol de la navigation, l'ouverture d'une page).
pub fn refresh_if_stale(cx: &mut App) {
    if cx.global::<Pages>().state.stale(Instant::now()) {
        refresh(cx);
    }
}

/// Range la liste lue ; faux si une demande plus récente l'a dépassée.
fn settle(cx: &mut App, serial: u64, list: Vec<ViewPage>) -> bool {
    if cx.global::<Pages>().state.serial != serial {
        return false;
    }
    cx.global_mut::<Pages>().state.accept(serial);
    post(cx, list);
    true
}

/// Montre cette liste : chaque page a sa route, ce qui les attendait se réveille.
fn post(cx: &mut App, list: Vec<ViewPage>) {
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
    cx.global_mut::<Pages>().list = list;
    let tick = tick(cx);
    cx.notify(tick.entity_id());
    if arrived {
        route::replace(current, cx);
    }
}

/// Les vues des pages que la navigation montre à ce compte, dans leur ordre.
pub fn front(cx: &App) -> Vec<ViewAddress> {
    let pages = cx
        .try_global::<Pages>()
        .map(|pages| pages.list.as_slice())
        .unwrap_or_default();
    let shown = pages.iter().filter(|page| !page.admin && !page.hidden);
    shown.filter_map(|page| Some(address_of(&page.nav, cx)?.0)).collect()
}

/// L'hôte d'une page inconnue peut-il dire « introuvable » (registre établi, aucune lecture en vol) ?
pub fn may_say_missing(cx: &App) -> bool {
    cx.try_global::<Pages>()
        .is_none_or(|pages| pages.state.may_say_missing())
}

/// La vue qui sert ce `nav`, et si c'est une page EMPILÉE par un geste ; la requête du `nav` est l'état de la vue.
pub fn address_of(nav: &str, cx: &App) -> Option<(ViewAddress, bool)> {
    let route = Route::parse(nav);
    let page = page_at(&route.path, cx)?;
    let (path, state, stacked) = address::read(&route, &page.view);
    Some((
        ViewAddress {
            plugin_id: page.plugin_id.clone(),
            path,
            state,
        },
        stacked,
    ))
}

fn page_at<'a>(path: &str, cx: &'a App) -> Option<&'a ViewPage> {
    cx.try_global::<Pages>()?.list.iter().find(|page| page.nav == path)
}

/// La vue de l'entrée elle-même.
pub fn entry_view(path: &str, cx: &App) -> Option<String> {
    page_at(path, cx).map(|page| page.view.clone())
}
