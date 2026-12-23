//! WATCH TOGETHER — la séance de l'appareil telle que le moteur la dit (`WatchTogetherProvider`),
//! ouverte à la connexion et suivie par l'évènement `session` ; le bouton de la barre (tenu par la
//! coquille) ouvre son panneau (`WatchTogetherPanel`). Rien ne se décide ici : la salle, les
//! membres dans l'ordre, les invitations, « ailleurs », les droits viennent de `SessionView`.
//!
//! L'adhésion est PAR APPAREIL (`watchTogether.deviceMembership`) : le moteur ne livre la salle
//! qu'aux appareils liés, et « ailleurs » aux autres — on affiche ce qu'il dit.
mod affinity;
mod bubbles;
mod chat;
mod detail_action;
mod inbox;
mod invite_view;
mod lobby;
mod notices;
mod panel;
mod playback_overlay;
mod room;
mod room_view;
mod rows;

use gpui::{App, AppContext, Bounds, Context, Entity, Global, IntoElement, Pixels, Render, Subscription, Window};
use tentacle_client::{ChatView, Event, WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent, WtSessionView};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, i18n, layers, route, session};

pub struct Seat {
    /// `None` tant que le moteur n'a pas répondu.
    view: Option<WtSessionView>,
    chat: Option<ChatView>,
    open: bool,
    anchor: Option<Bounds<Pixels>>,
    /// Un geste en cours (les boutons se figent, « Création… »).
    busy: bool,
    opened: bool,
    /// Les invitations que la boîte a déjà montrées (`inbox.rs`).
    inbox_seen: inbox::Seen,
    /// Le groupe dont l'avis « ailleurs » a été masqué.
    elsewhere_dismissed: Option<String>,
    _session: Subscription,
    _route: Subscription,
    _events: Option<Subscription>,
}

struct SeatHandle(Entity<Seat>);

impl Global for SeatHandle {}

pub fn init(cx: &mut App) {
    chat::init(cx);
    bubbles::init(cx);
    affinity::init(cx);
    detail_action::init(cx);
    let seat = cx.new(Seat::new);
    cx.set_global(SeatHandle(seat.clone()));
    // Proposé seulement quand on peut rejoindre (`WatchTogetherButton.tsx` : ni invité de la Famille,
    // ni `mayJoin` faux — « aucune trace de Watch Together ») ; la barre lit `bar::available`.
    bar::provide_when(cx, BarAction::WatchTogether, offered, |anchor, _, cx| {
        toggle(anchor, cx)
    });
    let notices = seat.clone();
    layers::register(cx, layers::OVERLAY, move |_, cx| {
        seat.read(cx).open.then(|| seat.clone().into_any_element())
    });
    // « Ailleurs » et « Lecture de groupe en cours » : en pilule, en bas de l'écran.
    let playing = notices.clone();
    layers::register(cx, layers::OVERLAY, move |window, cx| {
        notices::layer(notices.clone(), window, cx)
    });
    // Sur le lecteur du titre de la salle : les avatars du groupe et la puce d'attente.
    layers::register(cx, layers::OVERLAY, move |window, cx| {
        playback_overlay::layer(&playing, window, cx)
    });
}

/// Échap sur la modale de l'affinité : la quitter ; rend vrai si elle était ouverte.
pub(crate) fn affinity_escape(cx: &mut App) -> bool {
    affinity::escape(cx)
}

/// La pilule « Lecture de groupe en cours » est-elle là (l'affinité se pose au-dessus) ?
pub(crate) fn group_playback_shown(cx: &App) -> bool {
    let Some(seat) = cx.try_global::<SeatHandle>().map(|handle| handle.0.clone()) else {
        return false;
    };
    let path = route::current(cx).path;
    let Some(room) = seat.read(cx).view.as_ref().and_then(|view| view.room.as_ref()) else {
        return false;
    };
    let live = room.members.iter().any(|member| member.in_playback) || !room.waiting_for_user_ids.is_empty();
    room.item_id.is_some() && live && !path.starts_with("/watch/")
}

/// Ferme le panneau s'il est ouvert (Échap) — et le sélecteur d'emojis du chat.
pub(crate) fn close(cx: &mut App) {
    chat::close_picker(cx);
    if let Some(seat) = cx.try_global::<SeatHandle>().map(|handle| handle.0.clone()) {
        seat.update(cx, |seat, cx| {
            if seat.open {
                tentacle_gpui_kit::comeback::escape_spent();
                seat.close(cx);
            }
        });
    }
}

fn toggle(anchor: Option<Bounds<Pixels>>, cx: &mut App) {
    let Some(seat) = cx.try_global::<SeatHandle>().map(|handle| handle.0.clone()) else {
        return;
    };
    if !seat.read(cx).open && !offered(cx) {
        return;
    }
    seat.update(cx, |seat, cx| {
        seat.open = !seat.open;
        bar::set_open(cx, BarAction::WatchTogether, seat.open);
        seat.anchor = anchor;
        if seat.open {
            seat.refresh(cx);
        }
        cx.notify();
    });
    cx.refresh_windows();
}

/// Watch Together existe-t-il pour ce compte ici ? (Serveur ou direct : `watchTogether.session`.)
/// Jamais pour un INVITÉ de la Famille (le serveur lui refuse Watch Together).
fn available(cx: &App) -> bool {
    session::view(cx).is_some()
        && feature(cx, "watchTogether.session")
        && !session::profile_session(cx).is_some_and(|profile| profile.guest)
}

/// Le bouton de la barre est-il proposé ? Il faut aussi que l'accès du compte permette de
/// rejoindre (`may_join`), su une fois la séance ouverte — rien avant.
fn offered(cx: &App) -> bool {
    available(cx)
        && cx
            .try_global::<SeatHandle>()
            .and_then(|handle| handle.0.read(cx).view.as_ref().map(|view| view.may_join))
            .unwrap_or(false)
}

/// Une fonction du registre du moteur, rendue ici (`Feature` / `Supply`).
pub(crate) fn feature(cx: &App, key: &str) -> bool {
    session::features(cx).is_some_and(|view| {
        view.features
            .iter()
            .any(|feature| feature.key == key && feature.available)
    })
}

impl Seat {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut seat = Self {
            view: None,
            chat: None,
            open: false,
            anchor: None,
            busy: false,
            opened: false,
            inbox_seen: Default::default(),
            elsewhere_dismissed: None,
            _session: session::observe(cx, |seat: &mut Seat, cx| seat.session_changed(cx)),
            // Une navigation ferme le panneau (le calque de la référence suit la page).
            _route: route::observe(cx, |seat: &mut Seat, cx| {
                if seat.open {
                    seat.close(cx);
                }
                // De retour à l'accueil : une invitation en attente s'y présente.
                seat.consider_inbox(cx);
            }),
            _events: None,
        };
        seat.session_changed(cx);
        seat
    }

    fn session_changed(&mut self, cx: &mut Context<Self>) {
        if self._events.is_none() && engine::is_installed(cx) {
            self._events = Some(engine::on_event(cx, |seat: &mut Seat, event, cx| {
                if let Event::WatchTogether(event) = event {
                    seat.on_engine(event, cx);
                }
            }));
            chat::attach(cx);
            bubbles::attach(cx);
            affinity::attach_global(cx);
        }
        if !available(cx) {
            self.view = None;
            self.open = false;
            bar::set_open(cx, BarAction::WatchTogether, false);
            self.opened = false;
            cx.notify();
            return;
        }
        if !self.opened {
            self.opened = true;
            self.ask(WatchTogetherIntent::SessionOpen, cx);
        }
    }

    fn on_engine(&mut self, event: &WatchTogetherEvent, cx: &mut Context<Self>) {
        match event {
            WatchTogetherEvent::Session {
                view, toasts, follow, ..
            } => {
                self.view = Some((**view).clone());
                // La pastille du bouton de la barre : les invitations en attente de réponse.
                bar::set_badge(cx, BarAction::WatchTogether, view.invites.len());
                for said in toasts {
                    let params: Vec<(&str, String)> = said
                        .params
                        .iter()
                        .flatten()
                        .map(|(name, value)| (*name, value.clone()))
                        .collect();
                    // Les clés des avis du moteur sont celles de l'espace `watchTogether` (`invitedBy`…).
                    let key = if said.key.contains(':') {
                        said.key.to_string()
                    } else {
                        format!("watchTogether:{}", said.key)
                    };
                    toast::show(cx, i18n::tr_with(&key, &params));
                }
                // Le titre que la salle lance : on le suit (le premier du groupe : tout le monde).
                if let Some(follow) = follow {
                    let target = format!("/watch/{}", follow.item_id);
                    let here = route::current(cx).path;
                    let watching = here.starts_with("/watch/");
                    if here != target && (follow.first_launch || watching) {
                        route::navigate(target.as_str(), cx);
                    }
                }
                self.consider_inbox(cx);
                cx.notify();
            }
            WatchTogetherEvent::Chat { view } => {
                self.chat = Some((**view).clone());
                cx.notify();
            }
            _ => {}
        }
    }

    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.ask(WatchTogetherIntent::SessionView, cx);
    }

    pub(crate) fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        bar::set_open(cx, BarAction::WatchTogether, false);
        cx.notify();
        cx.refresh_windows();
    }

    /// Un geste de séance ; la vue revient par la réponse (ou l'évènement `session`). Un refus :
    /// l'avis « Une erreur est survenue » (`errorGeneric`).
    pub(crate) fn ask(&mut self, intent: WatchTogetherIntent, cx: &mut Context<Self>) {
        self.ask_or_say(intent, "watchTogether:errorGeneric", cx);
    }

    /// Un geste de séance, et l'avis à dire s'il est refusé (`refused`, une clé de texte).
    pub(crate) fn ask_or_say(&mut self, intent: WatchTogetherIntent, refused: &'static str, cx: &mut Context<Self>) {
        let created = matches!(intent, WatchTogetherIntent::SessionCreate { .. });
        let client = engine::client(cx);
        self.busy = true;
        cx.notify();
        cx.spawn(async move |seat, cx| {
            let answer = client.ask(intent).await;
            let _ = seat.update(cx, |seat, cx| {
                seat.busy = false;
                match answer {
                    Ok(WatchTogetherAnswer::SessionOpen(view) | WatchTogetherAnswer::SessionView(view)) => {
                        bar::set_badge(cx, BarAction::WatchTogether, view.invites.len());
                        seat.view = Some(*view);
                        seat.consider_inbox(cx);
                    }
                    Ok(_) if created => {
                        seat.close(cx);
                        room::open(cx.entity(), room::View::Room { fresh: true }, cx);
                    }
                    Ok(_) => {}
                    Err(_) => toast::show(cx, i18n::tr(refused)),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for Seat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        panel::render(self, window, cx)
    }
}
