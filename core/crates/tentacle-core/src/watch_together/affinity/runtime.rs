//! L'affinité VIVANTE de l'appareil (`useAffinitySession` + `useAffinityDeck`) : `wt:affinity`
//! appliqué, la séance relue au montage d'une salle et à chaque reconnexion, ma pile tenue en
//! SÉRIE (rejoindre, recharges, votes, annulations), et la vue dite à l'écran.

use serde_json::Value;

use super::events::{EventContext, handle_message, reconcile};
use super::model::AffinityMessage;
use super::queue::{enqueue, refill_if_needed};
use super::rest;
use super::state::{AffinityRuntime, DeckOp};
use super::store::{NOTICE_MS, Toast};
use super::view::{AffinityScreen, AffinityView, Images, build, screen_of};
use crate::context::CoreContext;
use crate::door::Event;
use crate::session::SessionMode;
use crate::watch_together::WatchTogetherEvent;
use crate::watch_together::server::runtime as server;

pub(super) fn self_id(context: &CoreContext) -> String {
    context.session.user_id().unwrap_or_default()
}

fn name_of(context: &CoreContext, user_id: Option<&str>) -> String {
    let room = server::room(context);
    user_id
        .and_then(|id| room?.members.into_iter().find(|member| member.user_id == id))
        .map(|member| member.username)
        .unwrap_or_default()
}

/// La vue de l'affinité, telle qu'à cet instant.
pub fn view(context: &CoreContext) -> AffinityView {
    let room = server::room(context);
    let server_mode = context.session.mode() == Some(SessionMode::Server);
    let jellyfin = context.jellyfin().ok();
    let poster = |card: &Value| {
        let jellyfin = jellyfin.as_ref()?;
        let image = |id: &str| {
            jellyfin.url(
                &format!("/Items/{id}/Images/Primary"),
                &[("maxHeight", "900"), ("quality", "85")],
            )
        };
        crate::discovery::reco_view::reco_poster_url_sized(card, image, "w500")
    };
    let item_poster = |item_id: &str| {
        let jellyfin = jellyfin.as_ref()?;
        Some(jellyfin.url(
            &format!("/Items/{item_id}/Images/Primary"),
            &[("width", "240"), ("quality", "85")],
        ))
    };
    let language = context.net.language().unwrap_or_default();
    let id = self_id(context);
    let photo = |user_id: &str, has_avatar: bool, tag: Option<&str>| {
        crate::watch_together::presentation::member_photo(context, user_id, has_avatar, tag)
    };
    let images = Images {
        poster: &poster,
        item_poster: &item_poster,
        photo: &photo,
    };
    context.read_state(|runtime: &AffinityRuntime| build(runtime, room.as_ref(), &id, server_mode, &images, &language))
}

/// Dit la vue à l'écran, avec les avis à montrer.
pub(super) fn say(context: &CoreContext, toasts: Vec<Toast>) {
    let event = WatchTogetherEvent::Affinity {
        view: Box::new(view(context)),
        toasts,
    };
    context.events.emit(&Event::WatchTogether(event));
}

/// Après tout changement du magasin : la pile montée ou démontée, le choix du type compté, les
/// recharges — puis la vue dite.
pub(super) fn settle(context: &CoreContext, toasts: Vec<Toast>) {
    let id = self_id(context);
    let (join, count) = context.with_state(|runtime: &mut AffinityRuntime| {
        let screen = runtime.store.open.then(|| screen_of(runtime, &id));
        // La pile est montée sous le match aussi (sa file, son annulation tiennent).
        let wanted = runtime
            .store
            .state
            .as_ref()
            .filter(|_| matches!(screen, Some(AffinityScreen::Deck | AffinityScreen::Match)))
            .map(|state| state.session_id);
        let mut join = None;
        if wanted != runtime.deck_session {
            runtime.generation += 1;
            runtime.deck = Default::default();
            runtime.error = false;
            runtime.save_failed = false;
            runtime.refilling = false;
            runtime.ops.clear();
            runtime.deck_session = wanted;
            join = wanted.map(|session| DeckOp::Join {
                generation: runtime.generation,
                session,
            });
        }
        let kinds_shown = screen == Some(AffinityScreen::Kinds);
        let count = kinds_shown && !runtime.kinds_requested;
        if count {
            runtime.kinds_requested = true;
            runtime.kinds = None;
            runtime.kinds_failed = false;
        } else if !kinds_shown {
            runtime.kinds_requested = false;
        }
        (join, count)
    });
    if let Some(join) = join {
        enqueue(context, join);
    }
    if count {
        super::actions::count_kinds(context);
    }
    refill_if_needed(context);
    say(context, toasts);
}

/// Un message `wt:affinity` du canal du serveur.
pub fn on_message(context: &CoreContext, raw: &Value) {
    let Ok(message) = serde_json::from_value::<AffinityMessage>(raw.clone()) else {
        return;
    };
    let id = self_id(context);
    let names = |user: Option<&str>| name_of(context, user);
    let outcome = context.with_state(|runtime: &mut AffinityRuntime| {
        let event = EventContext {
            self_id: &id,
            watching: runtime.watching,
            now: context.now_ms(),
            name_of: &names,
        };
        handle_message(&mut runtime.store, message, &event)
    });
    if !outcome.applied {
        return;
    }
    if let Some(notice) = outcome.notice {
        schedule_notice_clear(context, notice);
    }
    if outcome.deck_opened {
        context
            .events
            .emit(&Event::WatchTogether(WatchTogetherEvent::AffinityDeckOpened));
    }
    settle(context, outcome.toasts);
}

pub(super) fn schedule_notice_clear(context: &CoreContext, id: u64) {
    let task = context.clone();
    let handle = context.timers.after(NOTICE_MS, move || {
        if task.with_state(|runtime: &mut AffinityRuntime| runtime.store.clear_notice(id)) {
            say(&task, Vec::new());
        }
    });
    if let Some(previous) = context.with_state(|runtime: &mut AffinityRuntime| runtime.notice_timer.replace(handle)) {
        previous.cancel();
    }
}

/// Relit la séance, puis accorde l'écran à ce qu'elle est devenue (montage, reconnexion, périmée).
pub fn refresh(context: &CoreContext) {
    if context.session.mode() != Some(SessionMode::Server) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        let mark = task.read_state(|runtime: &AffinityRuntime| runtime.store.fetch_mark());
        let Ok(state) = rest::current(&task).await else { return };
        let id = self_id(&task);
        let names = |user: Option<&str>| name_of(&task, user);
        let toasts = task.with_state(|runtime: &mut AffinityRuntime| {
            if !runtime.store.apply_fetch(state, mark) {
                return None;
            }
            let event = EventContext {
                self_id: &id,
                watching: runtime.watching,
                now: task.now_ms(),
                name_of: &names,
            };
            Some(reconcile(&mut runtime.store, &event))
        });
        if let Some(toasts) = toasts {
            settle(&task, toasts);
        }
    });
}

/// La salle de la séance a (peut-être) changé : une autre salle repart de zéro, et se relit.
pub fn on_room(context: &CoreContext, group_id: Option<&str>) {
    let changed = context.with_state(|runtime: &mut AffinityRuntime| {
        if runtime.group_id.as_deref() == group_id {
            return false;
        }
        runtime.reset();
        runtime.group_id = group_id.map(str::to_owned);
        true
    });
    if !changed {
        return;
    }
    if group_id.is_some() {
        refresh(context);
    }
    say(context, Vec::new());
}
