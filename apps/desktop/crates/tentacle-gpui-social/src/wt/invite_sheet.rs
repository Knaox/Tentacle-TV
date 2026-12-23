//! LA FEUILLE « INVITER » : ouverte par le fauteuil « + » de la salle, ou par « Inviter » d'une fiche. Elle se
//! ferme une fois les invitations parties, et si la salle disparaît sous elle.
use gpui::{
    App, AppContext, Context, Entity, Global, IntoElement, ParentElement, Render, Styled, Subscription, WeakEntity,
    Window, div, px,
};
use tentacle_client::{
    Client, InvitableUser, Refused, WatchTogetherAnswer, WatchTogetherIntent, WtInviteCandidate as InviteCandidate,
};
use tentacle_gpui_kit::components::{InputEvent, InputState, modal};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::t;

use super::{Seat, invite_view};

pub struct InviteSheet {
    pub(super) seat: Entity<Seat>,
    pub(super) query: Entity<InputState>,
    pub(super) candidates: Resource<Vec<InviteCandidate>>,
    pub(super) selected: Vec<InvitableUser>,
    pub(super) sending: bool,
    _seat: Subscription,
    _query: Subscription,
}

/// La feuille à l'écran : vivante tant qu'elle est ouverte.
struct Shown(WeakEntity<InviteSheet>);

impl Global for Shown {}

pub fn open(seat: Entity<Seat>, cx: &mut App) {
    modal::open(cx, 520.0, move |window, cx| {
        let sheet = cx.new(|cx| InviteSheet::new(seat, window, cx));
        cx.set_global(Shown(sheet.downgrade()));
        sheet.into()
    });
}

/// La pile de l'affinité s'ouvre chez moi : la feuille, ouverte, se ferme.
pub fn close_if_open(cx: &mut App) {
    let open = cx
        .try_global::<Shown>()
        .is_some_and(|shown| shown.0.upgrade().is_some());
    if open && modal::is_open(cx) {
        modal::close(cx);
    }
}

async fn candidates(client: Client, query: String) -> Result<Vec<InviteCandidate>, Refused> {
    match client.ask(WatchTogetherIntent::InviteCandidates { query }).await? {
        WatchTogetherAnswer::InviteCandidates(list) => Ok(list),
        _ => Err(Refused::internal()),
    }
}

impl InviteSheet {
    fn new(seat: Entity<Seat>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("watchTogether:searchUsers")));
        query.update(cx, |state, cx| state.focus(window, cx));
        let _query = cx.subscribe_in(&query, window, |sheet: &mut Self, state, event: &InputEvent, _, cx| {
            if let InputEvent::Change = event {
                let text = state.read(cx).value().to_string();
                sheet.candidates.reload(
                    cx,
                    |sheet| &mut sheet.candidates,
                    move |client| candidates(client, text),
                );
            }
        });
        let _seat = cx.observe(&seat, |_, seat, cx| {
            if seat.read(cx).view.as_ref().is_none_or(|view| view.room.is_none()) {
                modal::close(cx);
            }
            cx.notify();
        });
        Self {
            seat,
            query,
            candidates: Resource::load(
                cx,
                |sheet| &mut sheet.candidates,
                |client| candidates(client, String::new()),
            ),
            selected: Vec::new(),
            sending: false,
            _seat,
            _query,
        }
    }

    /// En direct (SyncPlay), l'invitation se LIT chez l'invité : son délai et sa durée se disent.
    pub(super) fn hint(&self, cx: &App) -> &'static str {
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
}

impl Render for InviteSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let max_height = (window.viewport_size().height * 0.85).min(px(660.0));
        div()
            .flex()
            .flex_col()
            .max_h(max_height)
            .overflow_hidden()
            .child(invite_view::render(self, cx))
    }
}
