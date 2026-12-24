//! WATCH TOGETHER, LA PAGE (`/watch-together`) : une salle et ses fauteuils. La ligne de la colonne y mène ;
//! elle remplace le panneau de la barre et la modale du groupe. Dans un groupe : l'écran, chacun à sa place, le
//! titre au programme, la discussion. Sans groupe : la même salle, éteinte, et de quoi l'ouvrir.
//!
//! Rien ne se décide ici : la salle, l'ordre, les droits viennent du moteur (`WtSessionView`).
mod about;
mod closed;
mod guests;
mod ideas;
mod program;
mod view;
mod who;

use gpui::{App, AppContext, Context, Entity, ScrollHandle, Subscription};
use tentacle_client::WtInviteCandidate;
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{page, session};

use super::lobby::Lobby;
use super::{Seat, SeatHandle, affinity, chat, choice, feature};
pub(in crate::wt) use closed::label_text;
use ideas::{Idea, Turn};
use program::Program;

pub const PATH: &str = "/watch-together";

pub struct HallPage {
    seat: Entity<Seat>,
    program: Resource<Program>,
    program_id: Option<String>,
    /// Les titres qu'on pourrait prendre, et celui qui est à l'écran (`ideas.rs`).
    ideas: Resource<Vec<Idea>>,
    ideas_asked: bool,
    turn: Turn,
    /// Ceux qu'on pourrait inviter d'un clic, tant qu'on est seul (`guests.rs`).
    guests: Resource<Vec<WtInviteCandidate>>,
    guests_asked: bool,
    /// Combien ils sont : à chaque changement, l'affinité dit si elle s'offre.
    people: usize,
    /// La discussion, posée dans la page.
    talk: Option<Entity<chat::inline::Talk>>,
    /// En direct (SyncPlay) : les groupes en cours du Jellyfin.
    lobby: Option<Entity<Lobby>>,
    scroll: ScrollHandle,
    _seat: Subscription,
    _affinity: Option<Subscription>,
}

pub fn init(cx: &mut App) {
    route::register(cx, PATH, |_, _, _, cx| {
        let seat = cx.global::<SeatHandle>().0.clone();
        cx.new(|cx| HallPage::new(seat, cx)).into()
    });
    // Sans Watch Together ici (compte invité, accès refusé) : l'accueil. Tant qu'on ne sait pas, rien.
    route::add_guard(cx, |route: &Route, cx: &App| {
        let absent = session::features(cx).is_some() && !super::available(cx);
        (route.path == PATH && absent).then(|| Route::from("/"))
    });
}

/// La page est-elle à l'écran ?
pub fn shown(cx: &App) -> bool {
    route::current(cx).path == PATH
}

/// Ouvre la salle.
pub fn open(cx: &mut App) {
    route::navigate(PATH, cx);
}

/// La ligne de la colonne reste allumée tant que la page est là.
pub fn follow_route(cx: &mut App) {
    bar::set_open(cx, BarAction::WatchTogether, shown(cx));
}

impl HallPage {
    fn new(seat: Entity<Seat>, cx: &mut Context<Self>) -> Self {
        seat.update(cx, |seat, cx| seat.refresh(cx));
        let mut page = Self {
            _seat: cx.observe(&seat, |page: &mut Self, _, cx| {
                page.follow(cx);
                cx.notify();
            }),
            _affinity: affinity::observe(cx),
            seat,
            program: Resource::idle(),
            program_id: None,
            ideas: Resource::idle(),
            ideas_asked: false,
            turn: Turn::default(),
            guests: Resource::idle(),
            guests_asked: false,
            people: 0,
            talk: None,
            lobby: None,
            scroll: page::scroll(cx),
        };
        page.follow(cx);
        page
    }

    /// La séance a changé : le titre au programme (lu une fois par titre), la discussion, le salon en direct.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.seat.read(cx).view.clone() else {
            return;
        };
        let wanted = choice::shown(&view);
        if wanted != self.program_id {
            self.program_id = wanted.clone();
            self.program = match wanted {
                Some(id) => Resource::load(cx, |page| &mut page.program, move |client| program::load(client, id)),
                None => Resource::idle(),
            };
        }
        // Rien à l'écran encore : de quoi choisir, et qui inviter.
        let waiting = self.program_id.is_none() && view.elsewhere.is_none();
        if waiting && !self.ideas_asked {
            self.ideas_asked = true;
            self.ideas = Resource::load(cx, |page| &mut page.ideas, ideas::load);
        }
        self.relay_ideas(waiting, cx);
        self.follow_guests(&view, cx);
        let people = view.room.as_ref().map_or(0, |room| room.members.len());
        if people != self.people {
            self.people = people;
            affinity::refresh(cx);
        }
        let direct = feature(cx, "watchTogether.syncplay");
        if view.room.is_some() && !direct {
            if self.talk.is_none() {
                self.talk = chat::inline::Talk::new(cx);
            }
        } else {
            self.talk = None;
        }
        if view.room.is_none() && direct && view.elsewhere.is_none() {
            if self.lobby.is_none() {
                let seat = self.seat.clone();
                self.lobby = Some(cx.new(|cx| Lobby::new(seat, cx)));
            }
        } else {
            self.lobby = None;
        }
    }
}
