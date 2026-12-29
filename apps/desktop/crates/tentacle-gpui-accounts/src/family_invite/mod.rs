//! L'HÔTE de l'affiche d'invitation (`FamilyInvitationHost.tsx`) : au lancement, la Famille se lit ;
//! une invitation en attente, ni remise à plus tard ni écartée pendant ce lancement, fait paraître
//! l'AFFICHE — après « Qui regarde ? », jamais par-dessus le lecteur ni une autre modale, AVANT les
//! nouveautés (`decided`). Le moteur choisit l'invitation (`pick_poster_invitation`) parmi celles
//! auxquelles on peut répondre ; « Répondre » de Réglages › Famille la redemande (`request`).
//! Le serveur ne rend d'invitations qu'aux sessions PERSONNELLES.
//! Dite en direct par le serveur (`family:update`, évènement `family/changed`), une invitation se juge de nouveau.
//! Écarts : ni la cloche, ni « Bienvenue dans la famille de … » (le code PIN conseillé après un oui).
//!
//! ⚠️ NON ÉPROUVÉ — à éprouver par Damien : il faut un second compte qui invite.
mod poster;

use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use serde_json::Value;
use tentacle_client::{Event, FamilyEvent, IncomingInvitation, StartupWindow};
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::{engine, route, session};

#[derive(Default)]
struct Host {
    decided: bool,
    asking: bool,
    open: bool,
    /// Écartées pendant ce lancement (répondues, « Plus tard »).
    dismissed: Vec<String>,
    /// Demandée par « Répondre ».
    requested: Option<String>,
}

impl Global for Host {}

struct Watcher {
    _session: Subscription,
    _route: Subscription,
    /// Le moteur ; posé dès qu'il est là (la séance relue).
    events: Option<Subscription>,
}

impl Watcher {
    fn attach(&mut self, cx: &mut Context<Self>) {
        if self.events.is_some() || !engine::is_installed(cx) {
            return;
        }
        self.events = Some(engine::on_event(cx, |_, event, cx| {
            if matches!(event, Event::Family(FamilyEvent::Changed)) {
                cx.defer(changed);
            }
        }));
    }
}

struct WatcherHandle(#[allow(dead_code)] Entity<Watcher>);

impl Global for WatcherHandle {}

pub fn install(cx: &mut App) {
    cx.set_global(Host::default());
    let watcher = cx.new(|cx: &mut Context<Watcher>| {
        let mut watcher = Watcher {
            _session: session::observe(cx, |watcher: &mut Watcher, cx| {
                watcher.attach(cx);
                if !cx.global::<Host>().decided {
                    cx.defer(consider);
                }
            }),
            _route: route::observe(cx, |_, cx| {
                if !cx.global::<Host>().decided {
                    cx.defer(consider);
                }
            }),
            events: None,
        };
        watcher.attach(cx);
        watcher
    });
    cx.set_global(WatcherHandle(watcher));
}

/// L'hôte a tranché (rien à montrer, ou l'affiche refermée) : les nouveautés peuvent passer.
pub fn decided(cx: &App) -> bool {
    cx.try_global::<Host>().is_none_or(|host| host.decided && !host.open)
}

/// « Répondre » (Réglages › Famille) : l'affiche de CETTE invitation.
pub fn request(id: String, cx: &mut App) {
    if cx.has_global::<Host>() {
        let host = cx.global_mut::<Host>();
        host.requested = Some(id);
        host.decided = false;
    }
    consider(cx);
}

/// La Famille a changé ailleurs : une invitation est peut-être arrivée. Celle qui se montre, ou qui se juge, reste.
fn changed(cx: &mut App) {
    let host = cx.global_mut::<Host>();
    if host.open || host.asking {
        return;
    }
    host.decided = false;
    consider(cx);
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

fn waits_on(path: &str) -> bool {
    crate::guard::is_public(path)
        || path.starts_with("/who-is-watching")
        || path.starts_with("/watch")
        // Le lecteur des bandes-annonces (M-11) : un lecteur aussi.
        || path.starts_with("/trailer")
        || path.starts_with("/pair")
}

/// Tranche : rien, ou l'affiche ; puis ce qui attendait (les nouveautés).
fn settle(cx: &mut App) {
    cx.global_mut::<Host>().decided = true;
    crate::whats_new::consider(cx);
}

pub fn consider(cx: &mut App) {
    let Some(host) = cx.try_global::<Host>() else { return };
    if host.decided || host.asking || host.open || session::view(cx).is_none() {
        return;
    }
    if tentacle_gpui_kit::connectivity::offline(cx) {
        return;
    }
    if waits_on(&route::current(cx).path)
        || modal::is_open(cx)
        || crate::profiles::curtain_down(cx)
        || crate::profiles::opening_pending()
    {
        return;
    }
    // La proposition du code PIN passe AVANT ; tranchée, elle revient ici par la porte des nouveautés.
    if crate::startup::yields(StartupWindow::Family, cx) {
        return;
    }
    cx.global_mut::<Host>().asking = true;
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let read = crate::settings::read_family(client).await;
        cx.update(|cx| {
            cx.global_mut::<Host>().asking = false;
            let Ok(Some(found)) = read else {
                // Pas de Famille ici (ou refus) : rien à montrer, ce lancement.
                settle(cx);
                return;
            };
            let raw: Vec<Value> = found.overview["incoming"].as_array().cloned().unwrap_or_default();
            let answerable: Vec<IncomingInvitation> = raw
                .iter()
                .filter(|item| {
                    item["id"]
                        .as_str()
                        .is_some_and(|id| found.reading.answerable_invitations.iter().any(|known| known == id))
                })
                .filter_map(|item| serde_json::from_value(item.clone()).ok())
                .collect();
            let host = cx.global::<Host>();
            let picked = tentacle_client::pick_poster_invitation(
                &answerable,
                now_ms(),
                &host.dismissed,
                host.requested.as_deref(),
            )
            .map(|invitation| invitation.id.clone());
            cx.global_mut::<Host>().requested = None;
            let Some(id) = picked else {
                settle(cx);
                return;
            };
            let Some(invitation) = raw.into_iter().find(|item| item["id"].as_str() == Some(id.as_str())) else {
                settle(cx);
                return;
            };
            let host = cx.global_mut::<Host>();
            host.decided = true;
            host.open = true;
            poster::open(invitation, cx);
        });
    })
    .detach();
}

/// L'affiche s'est refermée : l'invitation est écartée pour ce lancement, puis les nouveautés.
fn closed(id: String, cx: &mut App) {
    if cx.has_global::<Host>() {
        let host = cx.global_mut::<Host>();
        host.open = false;
        if !host.dismissed.contains(&id) {
            host.dismissed.push(id);
        }
    }
    crate::whats_new::consider(cx);
}
