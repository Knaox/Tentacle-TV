//! CE QUI VIENT DE SE PÉRIMER — tiré de deux choses : ce que le cœur annonce déjà (`homeUpdate`, `userData`,
//! `offline/changed`, la session, les capacités, la musique : `music`), et les gestes aboutis (`writes`).
//!
//! L'ÉCHO : un geste de cet appareil annonce ses rangées tout de suite, puis le serveur Tentacle (ou la
//! socket de Jellyfin) dit que « l'état du compte a changé » un peu plus tard, pour TOUTES ses rangées à la
//! fois. Cette seconde annonce ne périme rien : ce que le geste changeait est déjà relu, le reste n'a pas bougé.

use super::key::IntentKey;
use super::writes::WRITES;
use super::{FreshnessEvent, Subject, music, reads::READS};
use crate::capabilities::{CapabilitiesEvent, FeaturesView};
use crate::context::CoreContext;
use crate::door::{Event, Intent};
use crate::library::LibraryEvent;
use crate::octave::door::OctaveEvent;
use crate::offline::OfflineEvent;
use crate::session::SessionEvent;

/// Le serveur retient son `home:update` jusqu'à cinq secondes après une progression.
pub const ECHO_MS: i64 = 7_000;
/// Le temps qu'un appareil neuf vienne se dire au serveur.
const REGISTERED_AFTER_MS: u64 = 4_500;

/// Ce qu'un écho redit : l'état des titres et les rangées qui en dépendent. Une notification ou un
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
    /// Quand un geste de CET appareil a changé l'état du compte.
    said: Option<i64>,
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

fn say(context: &CoreContext, about: Vec<Subject>, titles: Option<Vec<String>>, names: Option<Vec<String>>) {
    if !about.is_empty() || titles.is_some() {
        let here = context.read_state(|state: &StaleState| state.own);
        let event = FreshnessEvent::Stale {
            about,
            titles,
            names,
            here,
        };
        context.events.emit(&Event::Freshness(event));
    }
}

/// Une annonce qui nomme ce dont elle parle (une playlist, une liste) ; `None` : tout ce qui en parle.
pub(crate) fn announce_named(context: &CoreContext, about: Vec<Subject>, names: Option<Vec<String>>) {
    say(context, about, None, names);
}

/// Une annonce, sans ce qu'un geste d'ici a déjà dit.
fn announce(context: &CoreContext, about: Vec<Subject>, titles: Option<Vec<String>>) {
    let now = context.now_ms();
    let (about, titles) = context.with_state(|state: &mut StaleState| {
        let echoed = |subject: &Subject| ECHOED.contains(subject);
        if state.own {
            if titles.is_some() || about.iter().any(echoed) {
                state.said = Some(now);
            }
            return (about, titles);
        }
        if !state.said.is_some_and(|at| (0..ECHO_MS).contains(&(now - at))) {
            return (about, titles);
        }
        (about.into_iter().filter(|subject| !echoed(subject)).collect(), None)
    });
    say(context, about, titles, None);
}

/// Le serveur annonce que ceci a changé ailleurs.
pub(crate) fn say_changed(context: &CoreContext, about: &[Subject]) {
    announce(context, about.to_vec(), None);
}

/// Un appareil vient d'être validé, ou une TV jumelée : le serveur ne l'inscrit qu'au prochain relevé de CET appareil (deux
/// secondes pour un ordinateur, trois pour une TV). La liste relue tout de suite ne l'a pas encore : elle se relit une fois qu'il y est.
pub(crate) fn newcomer(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move {
        task.timers.wait(REGISTERED_AFTER_MS).await;
        say_changed(&task, &[Subject::Devices]);
    });
}

/// Un titre qu'on vient de faire réanalyser : l'annonce de Jellyfin suffit d'ordinaire, mais un canal fermé ne doit pas laisser
/// sa fiche figée. Elle se relit à 20 secondes, une minute, trois minutes.
pub(crate) fn follow_title(context: &CoreContext, item_id: &str) {
    let (task, item_id) = (context.clone(), item_id.to_owned());
    context.tasks.spawn(async move {
        for wait in [20_000, 40_000, 120_000] {
            task.timers.wait(wait).await;
            say(&task, Vec::new(), Some(vec![item_id.clone()]), None);
        }
    });
}

/// Un droit du compte a changé : aucune réponse gardée ne vaut plus.
pub(crate) fn say_rights(context: &CoreContext) {
    context.events.emit(&Event::Freshness(FreshnessEvent::Rights));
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
    if forget {
        music::forget(context);
    }
    say_everything(context, forget);
}

pub(crate) fn say_everything(context: &CoreContext, forget: bool) {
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
            failed: false,
            ..
        }) => by_gesture(context, || announce(context, Vec::new(), Some(vec![item_id.clone()]))),
        Event::Library(LibraryEvent::DeletionProgress { removed, .. }) if !removed.is_empty() => {
            announce(context, vec![Subject::Libraries], Some(removed.clone()));
        }
        Event::Offline(OfflineEvent::Changed) => announce(context, vec![Subject::Kept], None),
        Event::Octave(OctaveEvent::OrderSent { target }) => {
            if let Some(news) = music::of_order(target) {
                music::tell(context, news);
            }
        }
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
    music::boot(context);
}

/// Ce qu'un geste change s'il aboutit ; `None` : une lecture, une règle, un geste qui s'annonce lui-même.
pub(crate) fn changed_by(key: &IntentKey) -> Option<&'static [Subject]> {
    // Une intention que son champ range parmi les lectures n'est pas un geste.
    let reading = !key.written
        && key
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
