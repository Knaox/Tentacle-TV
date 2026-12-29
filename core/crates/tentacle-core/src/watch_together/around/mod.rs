//! LA SOIRÉE AUTOUR DU FILM, pour un téléphone et une tablette : ce qui se rappelle à soi quand la salle n'est pas à l'écran.
//!
//! - `pile` : le message reçu en passant, un seul avis, qui dit combien d'autres il recouvre ;
//! - `strip` : la ligne de l'accueil, une seule, la plus importante ;
//! - `notices` : ce que fait le groupe, dit par-dessus le film (trois au plus) ou dans l'app ;
//! - `series` : l'épisode d'une série mise au programme ;
//! - `lists` : les groupes de Jellyfin et les gens à inviter, relus tant qu'on les regarde.
//!
//! L'app dit où elle est (`aroundPlace`) ; sans cela, comme au bureau, rien de tout ceci ne tourne. Tout arrive par
//! l'évènement `watchTogether/around`.

mod door;
pub mod lists;
mod notices;
mod pile;
mod series;
mod strip;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::server::view::SessionView;
use super::{WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent};
use crate::context::CoreContext;
use crate::door::Event;

pub use door::{AroundAnswer, AroundIntent, handle};
pub use notices::RoomNotice;
pub use pile::AwayNote;
pub use strip::{HomeStrip, HomeStripKind};

/// Le temps de lire un message, et d'y répondre d'un appui.
const NOTE_MS: u64 = 6_000;

/// Où en est l'app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, rename = "WtPlaceNow")]
pub struct PlaceNow {
    /// Un message reçu peut paraître : ni le film, ni la musique, ni une saisie en cours.
    pub notes: bool,
    /// Le lecteur est devant.
    pub watching: bool,
    /// Un lecteur d'écran est actif : un message reste jusqu'à ce qu'on l'écarte.
    pub reader: bool,
}

/// Ce que l'app montre autour du film.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WtAround")]
pub struct Around {
    pub note: Option<AwayNote>,
    /// Combien d'autres messages il recouvre.
    pub under: u32,
    /// Par-dessus le film, le plus ancien d'abord.
    pub notices: Vec<RoomNotice>,
    pub strip: Option<HomeStrip>,
}

#[derive(Default)]
struct Held {
    /// L'app a dit où elle est : ce module la sert.
    served: bool,
    place: PlaceNow,
    session: Option<Box<SessionView>>,
    /// L'affinité lancée sans moi : qui, et de quels titres.
    pill: Option<super::affinity::view::AffinityPill>,
    /// Le groupe d'un autre appareil qu'on ne veut plus voir.
    hidden: Option<String>,
    pile: pile::Pile,
    notices: notices::Notices,
    said: Around,
    /// Le titre au programme, déjà regardé (`series`).
    aimed: Option<String>,
}

impl Held {
    fn view(&self) -> Around {
        Around {
            note: self.pile.note.clone(),
            under: self.pile.under,
            notices: self.notices.shown.clone(),
            strip: self
                .session
                .as_deref()
                .and_then(|session| strip::strip(session, self.pill.as_ref(), self.hidden.as_deref())),
        }
    }
}

/// Dit ce qui a changé ; `toasts` : à dire dans l'app, hors du lecteur.
fn tell(context: &CoreContext, toasts: Vec<RoomNotice>) {
    let changed = context.with_state(|held: &mut Held| {
        let view = held.view();
        let changed = view != held.said || !toasts.is_empty();
        held.said = view.clone();
        changed.then_some(view)
    });
    if let Some(view) = changed {
        let event = WatchTogetherEvent::Around {
            view: Box::new(view),
            toasts,
        };
        context.events.emit(&Event::WatchTogether(event));
    }
}

/// Le message affiché s'efface seul ; un autre venu entre-temps a son propre temps.
fn time_the_note(context: &CoreContext) {
    let key = context.read_state(|held: &Held| {
        let note = held.pile.note.as_ref().filter(|_| !held.place.reader);
        note.map(|note| note.key.clone())
    });
    let Some(key) = key else { return };
    let started = context.with_state(|held: &mut Held| held.pile.timed.replace(key.clone()) != Some(key.clone()));
    if !started {
        return;
    }
    let later = context.clone();
    context.timers.after(NOTE_MS, move || {
        let over = later.with_state(|held: &mut Held| {
            let same = held.pile.note.as_ref().is_some_and(|note| note.key == key) && !held.place.reader;
            if same {
                held.pile.clear();
            }
            same
        });
        if over {
            tell(&later, Vec::new());
        }
    });
}

fn hear_chat(context: &CoreContext, chat: &super::chat::view::ChatView) {
    context.with_state(|held: &mut Held| {
        let me = held.session.as_ref().and_then(|session| session.self_id.clone());
        let showing = held.place.notes && !chat.open;
        held.pile.hear(chat, me.as_deref(), showing);
    });
    time_the_note(context);
}

/// Ce que fait le groupe : par-dessus le film s'il est devant, sinon à dire dans l'app.
fn hear_notices(context: &CoreContext, news: Vec<notices::News>) -> Vec<RoomNotice> {
    let (toasts, timed) = context.with_state(|held: &mut Held| {
        let watching = held.place.watching;
        let added: Vec<RoomNotice> = news
            .into_iter()
            .filter_map(|news| held.notices.make(news, watching))
            .collect();
        if watching {
            (Vec::new(), added)
        } else {
            (added, Vec::new())
        }
    });
    for notice in timed {
        let later = context.clone();
        context.timers.after(u64::from(notice.stays_ms), move || {
            later.with_state(|held: &mut Held| held.notices.drop(notice.id));
            tell(&later, Vec::new());
        });
    }
    toasts
}

fn on_event(context: &CoreContext, event: &Event) {
    let Event::WatchTogether(event) = event else { return };
    if !context.read_state(|held: &Held| held.served) {
        return;
    }
    let toasts = match event {
        WatchTogetherEvent::Session { view, toasts, .. } => {
            context.with_state(|held: &mut Held| {
                if !view.is_in_group {
                    held.pile = pile::Pile::default();
                    held.pill = None;
                }
                held.session = Some(view.clone());
            });
            series::aim(context);
            hear_notices(context, toasts.iter().map(notices::News::of_room).collect())
        }
        WatchTogetherEvent::Affinity { view, toasts } => {
            context.with_state(|held: &mut Held| held.pill = view.pill.clone());
            hear_notices(context, toasts.iter().map(notices::News::of_affinity).collect())
        }
        WatchTogetherEvent::Chat { view } => {
            hear_chat(context, view);
            Vec::new()
        }
        _ => return,
    };
    tell(context, toasts);
}

pub fn boot(context: &CoreContext) {
    let listener = context.clone();
    context.events.watch(move |event| on_event(&listener, event));
}

/// La soirée déjà ouverte n'a pas redit ce qu'elle est : on le lui demande.
fn catch_up(context: &CoreContext) {
    let context = context.clone();
    context.clone().tasks.spawn(async move {
        let answer = super::route::handle(&context, WatchTogetherIntent::SessionView).await;
        if let Ok(WatchTogetherAnswer::SessionView(view)) = answer {
            context.with_state(|held: &mut Held| held.session = Some(view));
            tell(&context, Vec::new());
        }
    });
}

fn place(context: &CoreContext, place: PlaceNow) {
    let unknown = context.with_state(|held: &mut Held| {
        held.place = place;
        held.served = true;
        held.session.as_ref().is_none_or(|session| session.transport.is_none())
    });
    if unknown {
        catch_up(context);
    }
    // Ce qui n'a pas pu paraître est entendu, il ne reviendra pas ; ce qui était affiché s'efface.
    hear_chat(context, &super::chat::view::chat_view(context));
    if !place.watching {
        context.with_state(|held: &mut Held| held.notices.shown.clear());
    }
    tell(context, Vec::new());
}
