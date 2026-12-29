//! LES NOTIFICATIONS (serveur seulement : `community.notifications`) : la ligne de la colonne est à la coquille ;
//! le geste (`BarAction::Notifications`) et le panneau, à droite de la colonne, sont ici.
//!
//! Un seul état pour toute l'app (`Bell`) : la liste du moteur, relue à l'ouverture, toutes les 30 s et quand
//! le serveur dit « notifications » (`home:update`) ; la sélection ; les lignes en train de partir ; les
//! affiches des titres dont elles parlent.
mod confirm;
mod destination;
mod panel;
mod parts;
mod posters;
mod row;
mod visual;

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use gpui::{App, AppContext, Context, Entity, Global, IntoElement, Render, Subscription, Task, Window};
use tentacle_client::{
    Client, CommunityAnswer, CommunityIntent, Event, LibraryEvent, NotificationCenter, NotificationRow, Refused,
};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::{layers, route, session};

/// Le rythme de relecture de la cloche (le `refetchInterval` du web).
const REFRESH: Duration = Duration::from_secs(30);
/// Ce que le panneau montre (le web en demande 20).
const LIMIT: u32 = 20;

pub struct Bell {
    center: Resource<NotificationCenter>,
    open: bool,
    selecting: bool,
    selected: HashSet<String>,
    /// Les lignes qui s'effacent (`animate-fade-out`, 300 ms) avant leur suppression.
    deleting: HashSet<String>,
    /// La confirmation « Tout supprimer » ouverte.
    confirm_all: bool,
    /// L'affiche de chaque titre de la bibliothèque nommé par une ligne, par identifiant.
    posters: HashMap<String, String>,
    _poll: Option<Task<()>>,
    _session: Subscription,
    _route: Subscription,
    _events: Option<Subscription>,
}

struct BellHandle(Entity<Bell>);

impl Global for BellHandle {}

pub fn init(cx: &mut App) {
    let bell = cx.new(Bell::new);
    cx.set_global(BellHandle(bell.clone()));
    // La pastille de la colonne suit la liste, panneau ouvert ou non.
    cx.observe(&bell, |bell, cx| {
        let unread = bell.read(cx).unread();
        publish_badge(unread, cx);
        if bell.read(cx).open {
            bell.update(cx, |bell, cx| bell.read_posters(cx));
        }
    })
    .detach();
    bar::provide(cx, BarAction::Notifications, |_, _, cx| toggle(cx));
    layers::register(cx, layers::OVERLAY, move |_, cx| {
        bell.read(cx).open.then(|| bell.clone().into_any_element())
    });
}

/// Le décalage de l'appareil, en minutes (Paris l'été : 120), lu par le kit (`device`).
pub(crate) fn tz_offset_minutes() -> f64 {
    f64::from(tentacle_gpui_kit::device::tz_offset_minutes())
}

/// Ferme le panneau s'il est ouvert (Échap).
pub(crate) fn close(cx: &mut App) {
    if let Some(bell) = cx.try_global::<BellHandle>().map(|handle| handle.0.clone()) {
        bell.update(cx, |bell, cx| {
            if bell.open {
                tentacle_gpui_kit::comeback::escape_spent();
                bell.close(cx);
            }
        });
    }
}

fn toggle(cx: &mut App) {
    // Sans serveur qui la sert, la cloche n'ouvre rien (son entrée est gardée par la barre).
    if !available(cx) {
        return;
    }
    let Some(bell) = cx.try_global::<BellHandle>().map(|handle| handle.0.clone()) else {
        return;
    };
    bell.update(cx, |bell, cx| {
        if bell.open {
            bell.close(cx);
        } else {
            bell.open = true;
            bar::set_open(cx, BarAction::Notifications, true);
            bell.reload(cx);
            bell.read_posters(cx);
            cx.notify();
        }
    });
    cx.refresh_windows();
}

async fn center(client: Client) -> Result<NotificationCenter, Refused> {
    let intent = CommunityIntent::NotificationsCenter {
        limit: Some(LIMIT),
        unread_only: false,
        fine_periods: false,
        tz_offset_minutes: tz_offset_minutes(),
        handheld: None,
    };
    match client.ask(intent).await? {
        CommunityAnswer::NotificationsCenter(center) => Ok(*center),
        _ => Err(Refused::internal()),
    }
}

/// La cloche n'existe qu'avec un serveur Tentacle qui la sert.
fn available(cx: &App) -> bool {
    session::view(cx).is_some()
        && session::features(cx).is_some_and(|view| {
            view.features
                .iter()
                .any(|feature| feature.key == "community.notifications" && feature.available)
        })
}

impl Bell {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut bell = Self {
            center: Resource::idle(),
            open: false,
            selecting: false,
            selected: HashSet::new(),
            deleting: HashSet::new(),
            confirm_all: false,
            posters: HashMap::new(),
            _poll: None,
            _session: session::observe(cx, |bell: &mut Bell, cx| bell.session_changed(cx)),
            _route: route::observe(cx, |bell: &mut Bell, cx| {
                if bell.open {
                    bell.close(cx);
                }
            }),
            _events: None,
        };
        bell.session_changed(cx);
        bell
    }

    /// Connexion, profil, fonctions du serveur : on relit (ou on se tait).
    fn session_changed(&mut self, cx: &mut Context<Self>) {
        if self._events.is_none() && engine::is_installed(cx) {
            self._events = Some(engine::on_event(cx, |bell: &mut Bell, event, cx| {
                if let Event::Library(LibraryEvent::HomeUpdate { carousels, .. }) = event
                    && carousels.iter().any(|name| name == "notifications")
                {
                    bell.reload(cx);
                }
            }));
        }
        if !available(cx) {
            self.center = Resource::idle();
            self._poll = None;
            self.open = false;
            bar::set_open(cx, BarAction::Notifications, false);
            publish_badge(0, cx);
            cx.notify();
            return;
        }
        self.reload(cx);
        if self._poll.is_none() {
            self._poll = Some(cx.spawn(async move |bell, cx| {
                loop {
                    cx.background_executor().timer(REFRESH).await;
                    if bell.update(cx, |bell, cx| bell.reload(cx)).is_err() {
                        break;
                    }
                }
            }));
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if !available(cx) {
            return;
        }
        self.center.reload(cx, |bell| &mut bell.center, center);
    }

    pub(crate) fn unread(&self) -> u32 {
        self.center.get().map_or(0, |center| center.unread_count)
    }

    pub(crate) fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        bar::set_open(cx, BarAction::Notifications, false);
        self.selecting = false;
        self.selected.clear();
        cx.notify();
        cx.refresh_windows();
    }

    /// Un clic sur une ligne : lue, le panneau se ferme, on va où elle mène (`useNotificationOpener`).
    pub(crate) fn open_row(&mut self, row: &NotificationRow, cx: &mut Context<Self>) {
        if self.selecting {
            self.toggle_selected(&row.id, cx);
            return;
        }
        if !row.read {
            self.ask(
                CommunityIntent::NotificationsRead {
                    id: Some(row.id.clone()),
                },
                cx,
            );
        }
        self.close(cx);
        if destination::resolved_at_click(row) {
            destination::open(row, cx);
        } else if let Some(target) = &row.route {
            route::navigate(target.as_str(), cx);
        }
    }

    pub(crate) fn toggle_selected(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.selected.remove(id) {
            self.selected.insert(id.to_owned());
        }
        cx.notify();
    }

    pub(crate) fn mark_all_read(&mut self, cx: &mut Context<Self>) {
        self.ask(CommunityIntent::NotificationsRead { id: None }, cx);
    }

    /// La croix d'une ligne : elle s'efface (300 ms), puis part.
    pub(crate) fn delete_one(&mut self, id: String, cx: &mut Context<Self>) {
        self.deleting.insert(id.clone());
        cx.notify();
        cx.spawn(async move |bell, cx| {
            cx.background_executor().timer(Duration::from_millis(300)).await;
            let _ = bell.update(cx, |bell, cx| {
                bell.deleting.remove(&id);
                bell.ask(CommunityIntent::NotificationsDelete { ids: Some(vec![id]) }, cx);
            });
        })
        .detach();
    }

    pub(crate) fn delete_selected(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.selected.drain().collect();
        self.selecting = false;
        self.ask(CommunityIntent::NotificationsDelete { ids: Some(ids) }, cx);
    }

    pub(crate) fn delete_all(&mut self, cx: &mut Context<Self>) {
        self.confirm_all = false;
        self.ask(CommunityIntent::NotificationsDelete { ids: None }, cx);
    }

    /// Un geste vers le serveur, puis la liste relue.
    fn ask(&mut self, intent: CommunityIntent, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |bell, cx| {
            let _ = client.ask(intent).await;
            let _ = bell.update(cx, |bell, cx| bell.reload(cx));
        })
        .detach();
        cx.notify();
    }
}

/// Le compte des non lues vers la barre : la pastille (« 9+ » au-delà de neuf) et la cloche pleine.
fn publish_badge(count: u32, cx: &mut App) {
    bar::set_badge(cx, BarAction::Notifications, count as usize);
}

impl Render for Bell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        panel::render(self, window, cx)
    }
}
