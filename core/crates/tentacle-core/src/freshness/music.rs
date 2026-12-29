//! LA MUSIQUE QUI CHANGE AILLEURS — les évènements `music:*` du canal des comptes (`/api/ws`) : un titre arrivé dans la
//! bibliothèque, un cœur posé au bureau, une playlist changée par un autre membre, une attente résolue. Chacun dit CE
//! qu'il périme et rien d'autre (`applyMusicEvent` d'api-client, au moteur) ; quand il nomme sa playlist ou sa liste,
//! les autres ne se relisent pas.
//!
//! - UNE RAFALE ne relit qu'une fois par fenêtre : une playlist importée de neuf mille titres se résout titre à titre.
//!   Le premier évènement se dit tout de suite, les suivants d'un coup à la fin de la fenêtre.
//! - UNE COUPURE du canal a pu en faire manquer : à son retour, toute la musique se relit, une fois.

use std::collections::BTreeMap;

use serde_json::Value;

use super::Subject::{self, *};
use super::stale;
use crate::context::CoreContext;
use crate::door::Event;
use crate::library::live::server_channel;
use crate::octave::door::{FavoriteChange, OctaveEvent};
use crate::octave::extension::provider;
use crate::octave::lists::outbox_driver;
use crate::octave::{releases, rows, search};

/// La fenêtre d'une rafale (`EVENT_COALESCE_MS`).
pub const WINDOW_MS: i64 = 2_000;

/// Tout ce dont parle la musique : l'extension apparue ou coupée, le canal revenu.
pub const EVERY_MUSIC: &[Subject] = &[
    MusicLibrary,
    MusicPlaylists,
    MusicLikes,
    MusicShelves,
    MusicOrders,
    MusicPending,
    MusicEnrich,
];
/// La même, et l'extension elle-même.
const PROVIDER: &[Subject] = &[
    Extensions,
    MusicLibrary,
    MusicPlaylists,
    MusicLikes,
    MusicShelves,
    MusicOrders,
    MusicPending,
    MusicEnrich,
    MusicReleases,
];

/// Ce qu'un évènement périme, et de quoi il parle : l'identifiant d'une playlist, la clé d'une liste, une rubrique.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MusicNews {
    pub about: &'static [Subject],
    pub name: Option<String>,
}

fn news(about: &'static [Subject], name: Option<&str>) -> MusicNews {
    MusicNews {
        about,
        name: name.map(str::to_owned),
    }
}

/// Ce que périme un message du canal ; `None` : il n'est pas de la musique, ou ne change rien. PUR.
pub fn of_message(message: &Value) -> Option<MusicNews> {
    let named = |field: &str| message[field].as_str();
    Some(match message["type"].as_str()? {
        "music:library" => news(&[MusicLibrary], None),
        "music:userdata" if favorites(message).is_empty() => return None,
        "music:userdata" => news(&[MusicLikes, MusicShelves], None),
        "music:playlist" => news(&[MusicPlaylists], named("playlistId")),
        "music:resolved" | "music:pending" => news(&[MusicPending, MusicLikes, MusicPlaylists], None),
        "music:shelves" => news(&[MusicShelves], named("section")),
        "music:listPrefs" => news(&[MusicOrders], named("key")),
        "music:enrich" => news(&[MusicEnrich], named("playlistId")),
        "music:provider" => news(PROVIDER, None),
        _ => return None,
    })
}

/// La cible d'un ordre parti (`octave.orderSent`) : « prefs:<liste> », « order:<playlist> », « shelf:<rubrique> ». PUR.
pub fn of_order(target: &str) -> Option<MusicNews> {
    let (kind, name) = target.split_once(':')?;
    let about: &'static [Subject] = match kind {
        "prefs" => &[MusicOrders],
        "order" => &[MusicPlaylists],
        "shelf" => &[MusicShelves],
        _ => return None,
    };
    Some(news(about, Some(name)))
}

/// Les cœurs qui ont changé, tels que le serveur les dit.
fn favorites(message: &Value) -> Vec<FavoriteChange> {
    let changes = message["changes"].as_array().into_iter().flatten();
    changes
        .filter_map(|change| {
            Some(FavoriteChange {
                jellyfin_id: change["jellyfinId"].as_str()?.to_owned(),
                favorite: change["favorite"].as_bool()?,
            })
        })
        .collect()
}

/// Une fenêtre ouverte : jusqu'à quand, et une annonce l'attend-elle ?
struct Window {
    until: i64,
    waiting: bool,
}

/// Ce que ce module retient d'un message à l'autre.
#[derive(Default)]
struct MusicWatch {
    windows: BTreeMap<String, Window>,
    /// Le canal s'est déjà ouvert pour cette séance.
    opened: bool,
}

fn gate(news: &MusicNews) -> String {
    format!("{:?}|{}", news.about, news.name.as_deref().unwrap_or_default())
}

fn say(context: &CoreContext, news: &MusicNews) {
    if news.about.contains(&MusicLibrary) || news.about.contains(&MusicPending) {
        rows::library_moved(context);
    }
    stale::announce_named(context, news.about.to_vec(), news.name.clone().map(|name| vec![name]));
}

/// Dit cette nouvelle maintenant si sa fenêtre est libre ; sinon une seule fois, à la fin de la fenêtre.
pub(super) fn tell(context: &CoreContext, news: MusicNews) {
    let (key, now) = (gate(&news), context.now_ms());
    let wait = context.with_state(|watch: &mut MusicWatch| {
        watch.windows.retain(|_, window| window.waiting || window.until > now);
        match watch.windows.get_mut(&key) {
            None => {
                let until = now + WINDOW_MS;
                watch.windows.insert(key.clone(), Window { until, waiting: false });
                Some(0)
            }
            Some(window) if window.waiting => None,
            Some(window) => {
                window.waiting = true;
                Some((window.until - now).max(1))
            }
        }
    });
    match wait {
        None => {}
        Some(0) => say(context, &news),
        Some(wait) => {
            let task = context.clone();
            context.tasks.spawn(async move {
                task.timers.wait(wait as u64).await;
                let until = task.now_ms() + WINDOW_MS;
                task.with_state(|watch: &mut MusicWatch| {
                    watch.windows.insert(key, Window { until, waiting: false });
                });
                say(&task, &news);
            });
        }
    }
}

/// Une autre séance : son canal s'ouvrira pour la première fois.
pub(super) fn forget(context: &CoreContext) {
    context.with_state(|watch: &mut MusicWatch| *watch = MusicWatch::default());
    rows::forget(context);
    releases::forget(context);
    search::forget_account(context);
}

/// Un import d'ici est fini : sa playlist est née, ses absents attendent.
pub(crate) fn import_ended(context: &CoreContext) {
    tell(context, news(&[MusicPlaylists, MusicPending], None));
}

/// Une sortie importée d'ici est là : « Vos imports », et les pages de l'extension qui la montrent.
pub(crate) fn release_ended(context: &CoreContext) {
    tell(context, news(&[MusicReleases], None));
}

/// Notre propre envoi, dit par le serveur à tous les appareils du compte : `octave.orderSent` suit et suffit.
fn own_order(context: &CoreContext, news: &MusicNews) -> bool {
    let Some(name) = news.name.as_deref() else { return false };
    match news.about {
        [MusicOrders] => outbox_driver::sending(context, &format!("prefs:{name}")),
        [MusicShelves] => outbox_driver::sending(context, &format!("shelf:{name}")),
        _ => false,
    }
}

fn on_message(context: &CoreContext, message: &Value) {
    if message["type"] == "auth_ok" {
        let again = context.with_state(|watch: &mut MusicWatch| std::mem::replace(&mut watch.opened, true));
        if again {
            tell(context, news(EVERY_MUSIC, None));
        }
        return;
    }
    if matches!(message["type"].as_str(), Some("music:provider" | "rights:changed")) {
        // Elle a changé, ou le droit de ce compte à la voir : l'extension gardée en mémoire ne vaut plus, avant la relecture
        // que l'annonce provoque.
        provider::forget(context);
    }
    let Some(news) = of_message(message) else { return };
    if message["type"] == "music:userdata" {
        let changes = favorites(message);
        context
            .events
            .emit(&Event::Octave(OctaveEvent::FavoritesChanged { changes }));
    }
    if !own_order(context, &news) {
        tell(context, news);
    }
}

/// Écoute le canal, une fois, à la naissance du cœur.
pub(super) fn boot(context: &CoreContext) {
    let listener = context.clone();
    server_channel::subscribe(context, move |message| on_message(&listener, message));
}
