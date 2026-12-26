//! CE QUI VIENT DE SE PÉRIMER — tiré de deux choses : ce que le cœur annonce déjà (`homeUpdate`, `userData`,
//! `offline/changed`, la session, les capacités), et les gestes aboutis (`writes`).
//!
//! L'ÉCHO : un geste de cet appareil annonce ses rangées tout de suite, puis le serveur Tentacle (ou la
//! socket de Jellyfin) redit la même chose un peu plus tard. La seconde annonce ne périme rien : les
//! réponses relues entre-temps disent déjà le nouvel état.

use std::collections::BTreeMap;

use super::key::IntentKey;
use super::writes::WRITES;
use super::{FreshnessEvent, Subject, reads::READS};
use crate::capabilities::{CapabilitiesEvent, FeaturesView};
use crate::context::CoreContext;
use crate::door::{Event, Intent};
use crate::library::LibraryEvent;
use crate::offline::OfflineEvent;
use crate::session::SessionEvent;

/// Le serveur retient son `home:update` jusqu'à cinq secondes après une progression.
pub const ECHO_MS: i64 = 7_000;

/// Ce qui s'entend deux fois : l'état des titres et les rangées qui en dépendent. Une notification ou un
/// ticket qui arrive juste après un geste est, elle, du nouveau.
const ECHOED: [Subject; 5] = [
    Subject::Resume,
    Subject::NextUp,
    Subject::Watched,
    Subject::Watchlist,
    Subject::Favorites,
];

/// Ce que ce module retient d'une annonce à l'autre.
#[derive(Default)]
pub struct StaleState {
    /// Quand un geste de CET appareil a périmé ce sujet.
    said: BTreeMap<Subject, i64>,
    /// Quand un geste d'ici a changé l'état d'un titre.
    titles_said: Option<i64>,
    /// L'annonce en cours vient d'un geste d'ici.
    own: bool,
    /// À qui étaient les réponses.
    owner: Option<(String, String)>,
    offline: bool,
    features: Option<String>,
}

/// Ce qu'une rangée à rafraîchir (`CarouselId`) périme, et si l'état de titres a bougé avec elle. PUR.
pub fn of_carousel(carousel: &str) -> (&'static [Subject], bool) {
    use Subject::*;
    match carousel {
        "continue_watching" => (&[Resume, NextUp], true),
        "next_up" => (&[NextUp], true),
        "watched" => (&[Watched], true),
        "recently_added" => (&[Latest, Libraries], false),
        "trending" | "featured" => (&[Featured], false),
        "watchlist" => (&[Watchlist], true),
        "favorites" => (&[Favorites], true),
        "notifications" => (&[Notifications, Tickets], false),
        // Une rangée servie par une extension.
        _ => (&[Extensions], false),
    }
}

fn say(context: &CoreContext, about: Vec<Subject>, titles: Option<Vec<String>>) {
    if !about.is_empty() || titles.is_some() {
        let event = FreshnessEvent::Stale { about, titles };
        context.events.emit(&Event::Freshness(event));
    }
}

/// Une annonce, sans ce qu'un geste d'ici a déjà dit.
fn announce(context: &CoreContext, about: Vec<Subject>, titles: Option<Vec<String>>) {
    let now = context.now_ms();
    let (about, titles) = context.with_state(|state: &mut StaleState| {
        if state.own {
            state.said.extend(about.iter().map(|subject| (*subject, now)));
            if titles.is_some() {
                state.titles_said = Some(now);
            }
            return (about, titles);
        }
        let echo = |said: Option<i64>| said.is_some_and(|at| (0..ECHO_MS).contains(&(now - at)));
        let news = about
            .into_iter()
            .filter(|subject| !ECHOED.contains(subject) || !echo(state.said.get(subject).copied()))
            .collect();
        (news, titles.filter(|_| !echo(state.titles_said)))
    });
    say(context, about, titles);
}

/// Ce que `work` annonce vient d'un geste de cet appareil : son écho ne périmera rien.
pub(crate) fn by_gesture<T>(context: &CoreContext, work: impl FnOnce() -> T) -> T {
    context.with_state(|state: &mut StaleState| state.own = true);
    let done = work();
    context.with_state(|state: &mut StaleState| state.own = false);
    done
}

fn on_home_update(context: &CoreContext, carousels: &[String]) {
    let mut about: Vec<Subject> = Vec::new();
    let mut titles = false;
    for carousel in carousels {
        let (subjects, moved) = of_carousel(carousel);
        for subject in subjects {
            if !about.contains(subject) {
                about.push(*subject);
            }
        }
        titles |= moved;
    }
    announce(context, about, titles.then(Vec::new));
}

/// La séance a changé : un autre compte ou un autre serveur fait oublier ; un nom, un droit, relire.
fn on_session(context: &CoreContext, session: Option<&crate::session::SessionView>) {
    let owner = session.map(|view| (view.server_url.clone(), view.user_id.clone()));
    let forget = context.with_state(|state: &mut StaleState| {
        let forget = state.owner != owner;
        state.owner = owner;
        state.features = None;
        forget
    });
    say_everything(context, forget);
}

fn say_everything(context: &CoreContext, forget: bool) {
    let event = FreshnessEvent::Everything { forget };
    context.events.emit(&Event::Freshness(event));
}

/// Le serveur a dit ce qu'il sait faire : ce qui en dépend est à relire, s'il dit autre chose qu'avant.
fn on_features(context: &CoreContext, view: &FeaturesView) {
    let told = serde_json::to_string(view).ok();
    let changed = context.with_state(|state: &mut StaleState| {
        let changed = state.features != told;
        state.features = told;
        changed
    });
    if changed {
        announce(context, vec![Subject::Server], None);
    }
}

/// Hors ligne, les réponses sont celles de l'appareil ; au retour, celles du serveur.
fn on_connectivity(context: &CoreContext) {
    let offline = crate::connectivity::offline_now(context);
    let changed =
        context.with_state(|state: &mut StaleState| std::mem::replace(&mut state.offline, offline) != offline);
    if changed {
        say_everything(context, false);
    }
}

fn on_event(context: &CoreContext, event: &Event) {
    match event {
        Event::Library(LibraryEvent::HomeUpdate { carousels, .. }) => on_home_update(context, carousels),
        Event::Library(LibraryEvent::UserData {
            item_id,
            pending: false,
            ..
        }) => by_gesture(context, || announce(context, Vec::new(), Some(vec![item_id.clone()]))),
        Event::Library(LibraryEvent::DeletionProgress { removed, .. }) if !removed.is_empty() => {
            announce(context, vec![Subject::Libraries], Some(removed.clone()));
        }
        Event::Offline(OfflineEvent::Changed) => announce(context, vec![Subject::Kept], None),
        Event::Capabilities(CapabilitiesEvent::Changed(view)) => on_features(context, view),
        Event::Session(SessionEvent::Changed { session }) => on_session(context, session.as_ref()),
        Event::Connectivity(crate::connectivity::ConnectivityEvent::Changed { .. }) => on_connectivity(context),
        Event::Connectivity(crate::connectivity::ConnectivityEvent::MigrationEnded) => say_everything(context, false),
        _ => {}
    }
}

/// Écoute le cœur, une fois, à sa naissance : ce qui se périme se dit AVANT l'évènement qui le cause.
pub fn boot(context: &CoreContext) {
    let listener = context.clone();
    context.events.watch(move |event| on_event(&listener, event));
}

/// Ce qu'un geste change s'il aboutit ; `None` : une lecture, une règle, un geste qui s'annonce lui-même.
pub(crate) fn changed_by(key: &IntentKey) -> Option<&'static [Subject]> {
    // `family.serverCall` : une route connue des lectures n'est pas un geste.
    let reading = key
        .narrowed
        .as_ref()
        .is_some_and(|name| READS.iter().any(|read| read.key == name));
    if reading {
        return None;
    }
    let write = key.find(WRITES, |write| write.key)?;
    (!write.about.is_empty()).then_some(write.about)
}

/// Lu avant que l'intention ne parte ; dit une fois qu'elle a abouti (`after`).
pub(crate) fn before(intent: &Intent) -> Option<&'static [Subject]> {
    IntentKey::of(intent).as_ref().and_then(changed_by)
}

pub(crate) fn after(context: &CoreContext, about: &'static [Subject]) {
    by_gesture(context, || announce(context, about.to_vec(), None));
}
