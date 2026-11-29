//! La MODALE de salle (`WatchTogetherRoomModal.tsx`) — ce qu'on voit juste après avoir créé une
//! salle, et d'où l'on invite. Une seule modale, deux vues qui glissent l'une vers l'autre (12
//! points dans le sens du geste, `--duration-menu-in`, `--ease-out`) ; la salle disparue (quittée,
//! dissoute), la modale se ferme d'elle-même.
use gpui::{
    Animation, AnimationExt, App, AppContext, Context, Entity, Global, IntoElement, ParentElement, Render, Styled,
    Subscription, WeakEntity, Window, div, px,
};
use tentacle_client::{
    Client, LibraryAnswer, LibraryIntent, MediaItem, Refused, RemoteDataAnswer, RemoteDataIntent, WatchTogetherAnswer,
    WatchTogetherIntent, WtInviteCandidate as InviteCandidate,
};
use tentacle_gpui_kit::components::{InputEvent, InputState, modal};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::{t, theme};

use super::{Seat, invite_view, room_view};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// `fresh` : juste créée (« Votre groupe est prêt »).
    Room {
        fresh: bool,
    },
    Invite,
}

pub struct RoomModal {
    pub(crate) seat: Entity<Seat>,
    pub(crate) view: View,
    /// Chaque changement de vue rejoue le glissement.
    turn: usize,
    forward: bool,
    pub(crate) program: Resource<MediaItem>,
    program_id: Option<String>,
    pub(crate) query: Entity<InputState>,
    pub(crate) candidates: Resource<Vec<InviteCandidate>>,
    pub(crate) selected: Vec<tentacle_client::InvitableUser>,
    pub(crate) sending: bool,
    pub(crate) leaving: bool,
    /// La salle a été vue : sa disparition (quittée, dissoute) ferme la modale. Juste après la
    /// création, la séance n'a pas encore la sienne.
    saw_room: bool,
    _seat: Subscription,
    _query: Subscription,
}

/// La modale de salle à l'écran (`roomModalStore`) : vivante tant qu'elle est ouverte.
struct Shown(WeakEntity<RoomModal>);

impl Global for Shown {}

/// Ouvre la modale sur la salle (ou sur « Inviter »).
pub fn open(seat: Entity<Seat>, view: View, cx: &mut App) {
    modal::open(cx, 480.0, move |window, cx| {
        let modal = cx.new(|cx| RoomModal::new(seat, view, window, cx));
        cx.set_global(Shown(modal.downgrade()));
        modal.into()
    });
}

/// La pile de l'affinité s'ouvre chez moi : la modale de salle, ouverte, se ferme (`closeRoomModal`).
pub fn close_if_open(cx: &mut App) {
    let open = cx
        .try_global::<Shown>()
        .is_some_and(|shown| shown.0.upgrade().is_some());
    if open && modal::is_open(cx) {
        modal::close(cx);
    }
}

async fn program(client: Client, item_id: String) -> Result<MediaItem, Refused> {
    match client
        .ask(LibraryIntent::RemoteData(RemoteDataIntent::Item { item_id }))
        .await?
    {
        LibraryAnswer::RemoteData(RemoteDataAnswer::Item(item)) => Ok(*item),
        _ => Err(Refused::internal()),
    }
}

async fn candidates(client: Client, query: String) -> Result<Vec<InviteCandidate>, Refused> {
    match client.ask(WatchTogetherIntent::InviteCandidates { query }).await? {
        WatchTogetherAnswer::InviteCandidates(list) => Ok(list),
        _ => Err(Refused::internal()),
    }
}

impl RoomModal {
    fn new(seat: Entity<Seat>, view: View, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("watchTogether:searchUsers")));
        let _query = cx.subscribe_in(
            &query,
            window,
            |modal: &mut RoomModal, state, event: &InputEvent, _, cx| {
                if let InputEvent::Change = event {
                    let text = state.read(cx).value().to_string();
                    modal.candidates.reload(
                        cx,
                        |modal| &mut modal.candidates,
                        move |client| candidates(client, text),
                    );
                }
            },
        );
        let _seat = cx.observe(&seat, |modal: &mut RoomModal, seat, cx| {
            // La salle disparue : la modale se ferme.
            let has_room = seat.read(cx).view.as_ref().is_some_and(|view| view.room.is_some());
            if has_room {
                modal.saw_room = true;
            } else if modal.saw_room {
                modal::close(cx);
                return;
            }
            modal.follow_program(cx);
            cx.notify();
        });
        let mut modal = Self {
            seat,
            view,
            turn: 0,
            forward: true,
            program: Resource::idle(),
            program_id: None,
            query,
            candidates: Resource::idle(),
            selected: Vec::new(),
            sending: false,
            leaving: false,
            saw_room: false,
            _seat,
            _query,
        };
        modal.follow_program(cx);
        if view == View::Invite {
            modal.load_candidates(cx);
        }
        modal
    }

    /// Le titre au programme : lu une fois par titre.
    fn follow_program(&mut self, cx: &mut Context<Self>) {
        let wanted = self
            .seat
            .read(cx)
            .view
            .as_ref()
            .and_then(|view| view.room.as_ref())
            .and_then(|room| room.item_id.clone());
        if wanted == self.program_id {
            return;
        }
        self.program_id = wanted.clone();
        self.program = match wanted {
            Some(id) => Resource::load(cx, |modal| &mut modal.program, move |client| program(client, id)),
            None => Resource::idle(),
        };
    }

    fn load_candidates(&mut self, cx: &mut Context<Self>) {
        let text = self.query.read(cx).value().to_string();
        self.candidates = Resource::load(
            cx,
            |modal| &mut modal.candidates,
            move |client| candidates(client, text),
        );
    }

    /// Ce que dit la vue « Inviter » : en direct (SyncPlay), l'invitation se LIT chez l'invité — son
    /// délai et sa durée se disent.
    pub(crate) fn invite_hint(&self, cx: &App) -> &'static str {
        let direct = self
            .seat
            .read(cx)
            .view
            .as_ref()
            .is_some_and(|view| view.transport == Some(tentacle_client::WtTransport::Syncplay));
        if direct {
            "watchTogether:direct.inviteHint"
        } else {
            "watchTogether:inviteHint"
        }
    }

    pub(crate) fn show(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        self.forward = view == View::Invite;
        self.view = view;
        self.turn += 1;
        if view == View::Invite {
            self.selected.clear();
            self.sending = false;
            self.load_candidates(cx);
            self.query.update(cx, |state, cx| state.focus(window, cx));
        }
        cx.notify();
    }
}

impl Render for RoomModal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let max_height = (window.viewport_size().height * 0.85).min(px(640.0));
        let content = match self.view {
            View::Room { fresh } => room_view::render(self, fresh, cx),
            View::Invite => invite_view::render(self, cx),
        };
        let shift = if self.forward { 12.0 } else { -12.0 };
        div()
            .flex()
            .flex_col()
            .max_h(max_height)
            .overflow_hidden()
            .child(content.with_animation(
                ("wt-room-view", self.turn),
                Animation::new(theme::DURATION_MENU_IN).with_easing(theme::ease_out()),
                move |content, t| content.opacity(t).ml(px(shift * (1.0 - t))).mr(px(-shift * (1.0 - t))),
            ))
    }
}

impl super::rows::HasSeat for RoomModal {
    fn seat(&self) -> Entity<Seat> {
        self.seat.clone()
    }
}
