//! WATCH TOGETHER — la séance de l'appareil telle que le moteur la dit, ouverte à la connexion et suivie par
//! l'évènement `session`. La ligne de la colonne (tenue par la coquille) mène à la salle (`page/`). Rien ne se
//! décide ici : la salle, les membres dans l'ordre, les invitations, « ailleurs », les droits viennent de
//! `SessionView`.
//!
//! L'adhésion est PAR APPAREIL (`watchTogether.deviceMembership`) : le moteur ne livre la salle qu'aux
//! appareils liés, et « ailleurs » aux autres — on affiche ce qu'il dit.
mod affinity;
mod bubbles;
mod chat;
mod choice;
mod detail_action;
mod hall;
mod inbox;
mod invite_sheet;
mod invite_view;
mod lobby;
mod notices;
mod page;
mod playback_overlay;
mod rows;

use gpui::{App, AppContext, Context, Div, Entity, Global, ParentElement, Styled, Subscription, div, px};
use tentacle_client::{
    ChatView, Event, WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent, WtAvatarFace, WtSessionView,
};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, i18n, layers, route, session, t, theme};

pub struct Seat {
    /// `None` tant que le moteur n'a pas répondu.
    view: Option<WtSessionView>,
    chat: Option<ChatView>,
    /// Un geste en cours (les boutons se figent, « Création… »).
    busy: bool,
    opened: bool,
    /// Les invitations que la boîte a déjà montrées (`inbox.rs`).
    inbox_seen: inbox::Seen,
    /// Le groupe dont l'avis « ailleurs » a été masqué.
    elsewhere_dismissed: Option<String>,
    /// Ce que la garde de lecture retient (`choice.rs`).
    choice: choice::Shared,
    /// L'adresse de lecture du titre au programme : la version choisie sur sa fiche, son instant.
    address: Option<route::Route>,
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
    choice::guard(seat.read(cx).choice.clone(), cx);
    cx.set_global(SeatHandle(seat.clone()));
    // Proposé seulement quand on peut rejoindre (`WatchTogetherButton.tsx` : ni invité de la Famille,
    // ni `mayJoin` faux — « aucune trace de Watch Together ») ; la barre lit `bar::available`.
    bar::provide_when(cx, BarAction::WatchTogether, offered, |_, _, cx| {
        page::open(cx);
    });
    page::init(cx);
    // « Ailleurs », « Lecture de groupe en cours », l'attente sur le film.
    notices::install(seat.clone(), cx);
    let playing = seat;
    // Sur le lecteur du titre de la salle : les avatars du groupe.
    layers::register(cx, layers::OVERLAY, move |window, cx| {
        playback_overlay::layer(&playing, window, cx)
    });
}

/// Échap sur la modale de l'affinité : la quitter ; rend vrai si elle était ouverte.
pub(crate) fn affinity_escape(cx: &mut App) -> bool {
    affinity::escape(cx)
}

/// Échap : le sélecteur d'emojis du chat, ouvert, se ferme.
pub(crate) fn close(cx: &mut App) {
    chat::close_picker(cx);
}

/// Une page d'avant l'app : on n'y a pas encore choisi qui regarde. Rien du groupe ne s'y montre.
pub(crate) fn before_the_app(path: &str) -> bool {
    ["/who-is-watching", "/login", "/register"].iter().any(|page| {
        path.strip_prefix(page)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// La séance telle que le moteur la dit.
pub(crate) fn seat_view(cx: &App) -> Option<WtSessionView> {
    cx.try_global::<SeatHandle>()?.0.read(cx).view.clone()
}

/// Le visage d'un membre (sa photo comprise) ; quelqu'un qui n'est plus là : son initiale.
pub(crate) fn face_of(user_id: &str, username: &str, cx: &App) -> WtAvatarFace {
    cx.try_global::<SeatHandle>()
        .and_then(|handle| {
            let view = handle.0.read(cx).view.as_ref()?;
            let rank = view.member_rows.iter().position(|row| row.member.user_id == user_id)?;
            view.member_faces.get(rank).cloned()
        })
        .unwrap_or_else(|| WtAvatarFace::of(username))
}

/// Une petite phrase, en retrait.
pub(crate) fn rows_note(said: String) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(21.0))
        .text_color(theme::palette().text_tertiary)
        .child(said)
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
            busy: false,
            opened: false,
            inbox_seen: Default::default(),
            elsewhere_dismissed: None,
            choice: Default::default(),
            address: None,
            _session: session::observe(cx, |seat: &mut Seat, cx| seat.session_changed(cx)),
            _route: route::observe(cx, |seat: &mut Seat, cx| {
                page::follow_route(cx);
                seat.follow_choice(cx);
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
                // Le titre que la salle lance : on le suit (le premier : tout le monde). Assis dans la salle, toujours.
                if let Some(follow) = follow {
                    let target = format!("/watch/{}", follow.item_id);
                    let here = route::current(cx).path;
                    self.let_pass(Some(&follow.item_id));
                    if here != target && here.starts_with("/watch/") {
                        // Il PREND LA PLACE du film d'avant : empilé, le quitter relançait l'ancien pour tous.
                        route::replace(target.as_str(), cx);
                    } else if here != target && (follow.first_launch || here == page::PATH) {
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

    /// Un geste de séance ; la vue revient par la réponse (ou l'évènement `session`). Un refus :
    /// l'avis « Une erreur est survenue » (`errorGeneric`).
    pub(crate) fn ask(&mut self, intent: WatchTogetherIntent, cx: &mut Context<Self>) {
        self.ask_or_say(intent, "watchTogether:errorGeneric", cx);
    }

    /// Un geste de séance, et l'avis à dire s'il est refusé (`refused`, une clé de texte).
    pub(crate) fn ask_or_say(&mut self, intent: WatchTogetherIntent, refused: &'static str, cx: &mut Context<Self>) {
        let created = matches!(intent, WatchTogetherIntent::SessionCreate { .. });
        let entered = matches!(
            intent,
            WatchTogetherIntent::SessionRespond { accept: true, .. } | WatchTogetherIntent::SessionJoinHere
        );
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
                        toast::show(cx, t!("watchTogether:roomReady"));
                        page::open(cx);
                    }
                    // Entré dans un groupe : sa salle, sauf si son film emmène déjà au lecteur.
                    Ok(_) if entered && !route::current(cx).path.starts_with("/watch/") => page::open(cx),
                    Ok(_) => {}
                    Err(_) => toast::failed(cx, i18n::tr(refused)),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::before_the_app;

    #[test]
    fn nothing_of_the_group_shows_before_a_profile_is_chosen() {
        for path in ["/who-is-watching", "/login", "/register", "/register/abc"] {
            assert!(before_the_app(path), "{path}");
        }
        for path in ["/", "/octave", "/watch-together", "/registered"] {
            assert!(!before_the_app(path), "{path}");
        }
    }
}
