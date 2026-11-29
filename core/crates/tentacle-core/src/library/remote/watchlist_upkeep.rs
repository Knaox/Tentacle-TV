//! L'ENTRETIEN DE MA LISTE (D-50), dans les deux modes : Ma liste est `UserData.Likes` chez
//! Jellyfin, avec serveur comme en direct (`account.rs`) — c'est donc le moteur qui retire un
//! titre vu, de lui-même, et l'écrit chez Jellyfin pour tous les clients.
//!
//! Trois moments :
//! - à la LECTURE de Ma liste (rangée de l'accueil, page) : un titre vu, même ailleurs (autre
//!   client, autre appareil), n'est plus montré et sort en fond ; une série à qui il reste un
//!   épisode se montre par lui (`WatchlistView::shown`) ;
//! - APRÈS un « vu » posé (`after_watched`) ; une lecture menée au bout, elle, passe par la lecture :
//!   Jellyfin annonce `UserDataChanged`, le relais fait relire Ma liste (`USER_DATA_CHANGED_CAROUSELS`),
//!   et la règle à la lecture la fait sortir — sur l'écriture RÉELLE de Jellyfin, même tardive ;
//! - à l'AJOUT (`on_added`) : un titre déjà vu repart de zéro, et le serveur oublie une remise
//!   automatique en attente (l'utilisateur a repris la main).
//!
//! Avec serveur, le retrait d'une série est noté (`/api/watchlist/auto-retired`, la route de
//! l'ancien web) : le serveur la remet dans Ma liste à l'arrivée d'un nouvel épisode.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;

use serde_json::json;

use super::account::{UserDataToggle, UserList, set_user_data, toggle_patch, user_list};
use super::cards::forget_lists;
use super::fetch::{Remote, join_all};
use super::home::{FIELDS, IMAGE_TYPES};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::HttpMethod;
use crate::jellyfin::models::MediaItem;
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::library::LibraryEvent;
use crate::library::account::watchlist_fate::{
    WatchlistFate, in_watchlist, series_fate, series_needs_episodes, series_signature, title_fate, watched_on_add,
};
use crate::library::live::gesture::tell_gesture;
use crate::session::SessionMode;

/// La route du serveur qui note un retrait automatique (celle de l'ancien web).
pub const AUTO_RETIRED_PATH: &str = "/api/watchlist/auto-retired";

/// Ce que le moteur retient entre deux lectures : le sort de chaque série tant que Jellyfin en
/// dit la même chose (aucune requête de plus à chaque accueil), et les retraits en vol.
#[derive(Default)]
pub struct WatchlistMemory {
    fates: HashMap<String, (String, WatchlistFate)>,
    retiring: HashSet<String>,
}

/// Ma liste telle qu'on la montre : les titres qui y restent (séries comprises, pour filtrer et
/// trier), et l'épisode qui remplace une série à qui il n'en reste qu'un.
#[derive(Clone, Debug, Default)]
pub struct WatchlistView {
    pub items: Vec<MediaItem>,
    pub episodes: HashMap<String, MediaItem>,
}

impl WatchlistView {
    /// Les titres à montrer : une série à qui il reste un épisode cède sa place à cet épisode.
    pub fn shown(&self, items: Vec<MediaItem>) -> Vec<MediaItem> {
        items
            .into_iter()
            .map(|item| self.episodes.get(&item.id).cloned().unwrap_or(item))
            .collect()
    }
}

fn memory_key(remote: &Remote, series_id: &str) -> String {
    format!("{}:{series_id}", remote.user_id)
}

/// Les épisodes DISPONIBLES d'une série, dans son ordre (spéciaux compris : la règle les écarte),
/// avec de quoi en faire une carte.
pub async fn available_episodes(remote: &Remote, series_id: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &format!("/Shows/{series_id}/Episodes"),
            &[
                ("userId", remote.user_id.as_str()),
                ("isMissing", "false"),
                ("enableUserData", "true"),
                ("fields", FIELDS),
                ("enableImageTypes", IMAGE_TYPES),
                ("imageTypeLimit", "1"),
            ],
        )
        .await
}

/// Le sort d'une série d'après ses épisodes, lus au besoin ; `None` : Jellyfin n'a pas répondu.
async fn series_fate_of(remote: &Remote, series_id: &str) -> Option<WatchlistFate> {
    available_episodes(remote, series_id)
        .await
        .ok()
        .map(|episodes| series_fate(&episodes))
}

/// Ma liste lue (`items`, films et séries), triée de ce qui est vu : un titre vu sort en fond.
pub async fn watchlist_view(context: &CoreContext, remote: &Remote, items: Vec<MediaItem>) -> WatchlistView {
    let known = |series: &MediaItem| {
        context.read_state(|memory: &WatchlistMemory| {
            memory
                .fates
                .get(&memory_key(remote, &series.id))
                .filter(|(signature, _)| *signature == series_signature(series))
                .map(|(_, fate)| fate.clone())
        })
    };
    let to_read: Vec<&MediaItem> = items
        .iter()
        .filter(|item| item.r#type == "Series" && series_needs_episodes(item) && known(item).is_none())
        .collect();
    let reads: Vec<Pin<Box<dyn Future<Output = Option<WatchlistFate>> + '_>>> = to_read
        .iter()
        .map(|series| Box::pin(series_fate_of(remote, &series.id)) as Pin<Box<dyn Future<Output = _>>>)
        .collect();
    for (series, fate) in to_read.iter().zip(join_all(reads).await) {
        if let Some(fate) = fate {
            let entry = (series_signature(series), fate);
            context
                .with_state(|memory: &mut WatchlistMemory| memory.fates.insert(memory_key(remote, &series.id), entry));
        }
    }
    let mut view = WatchlistView::default();
    for item in items {
        let fate = match item.r#type.as_str() {
            "Series" if series_needs_episodes(&item) => known(&item).unwrap_or(WatchlistFate::Keep),
            "Series" => WatchlistFate::Keep,
            _ => title_fate(&item),
        };
        match fate {
            WatchlistFate::Retire => spawn_retire(context, &item),
            WatchlistFate::ShowEpisode(episode) => {
                view.episodes.insert(item.id.clone(), *episode);
                view.items.push(item);
            }
            WatchlistFate::Keep => view.items.push(item),
        }
    }
    view
}

/// Ma liste telle qu'on la montre : sans ce qui est vu, une série à qui il reste un épisode
/// remplacée par cet épisode. Les vingt premiers (la rangée), ou tous.
pub async fn watchlist_shown(context: &CoreContext, remote: &Remote, all: bool) -> Result<Vec<MediaItem>, Refusal> {
    let view = watchlist_view(context, remote, user_list(remote, UserList::Watchlist, all).await?).await;
    Ok(view.shown(view.items.clone()))
}

/// Prend la main sur le retrait d'un titre : faux s'il est déjà en vol (lecture et geste se
/// croisent : un seul retrait part).
fn claim(context: &CoreContext, item_id: &str) -> bool {
    context.with_state(|memory: &mut WatchlistMemory| memory.retiring.insert(item_id.to_owned()))
}

/// Sort un titre vu de Ma liste, en fond, une fois à la fois.
fn spawn_retire(context: &CoreContext, item: &MediaItem) {
    if !claim(context, &item.id) {
        return;
    }
    let context = context.clone();
    let (item_id, series) = (item.id.clone(), item.r#type == "Series");
    context.tasks.clone().spawn(async move {
        if let Ok(remote) = Remote::open(&context) {
            retire(&context, &remote, &item_id, series).await;
        }
        context.with_state(|memory: &mut WatchlistMemory| memory.retiring.remove(&item_id));
    });
}

/// Le retrait chez Jellyfin, dit aux cartes et aux rangées ; une série retirée avec serveur est
/// notée pour revenir à son prochain épisode. Rend vrai si Jellyfin l'a pris.
pub async fn retire(context: &CoreContext, remote: &Remote, item_id: &str, series: bool) -> bool {
    if set_user_data(remote, UserDataToggle::Watchlist, item_id, false)
        .await
        .is_err()
    {
        return false;
    }
    forget_lists(context);
    context.events.emit(&Event::Library(LibraryEvent::UserData {
        item_id: item_id.to_owned(),
        user_data: Some(toggle_patch(UserDataToggle::Watchlist, false)),
        pending: false,
        failed: false,
    }));
    tell_gesture(context, &remote.user_id, UserDataToggle::Watchlist);
    if series
        && remote.mode == SessionMode::Server
        && let Ok(tentacle) = context.tentacle()
    {
        let body = json!({ "seriesId": item_id });
        let _ = tentacle.write(HttpMethod::Put, AUTO_RETIRED_PATH, Some(&body)).await;
    }
    true
}

async fn fetch_item(remote: &Remote, item_id: &str) -> Option<MediaItem> {
    let path = remote.user_path(&format!("Items/{item_id}"));
    remote.get::<MediaItem>(&path, &[]).await.ok()
}

/// Le titre de Ma liste que vise un titre : la SÉRIE d'un épisode ou d'une saison.
fn list_target(item: &MediaItem) -> &str {
    match (item.r#type.as_str(), item.series_id.as_deref()) {
        ("Episode" | "Season", Some(series)) if !series.is_empty() => series,
        _ => &item.id,
    }
}

/// Après un « vu » posé : le titre de Ma liste qu'il touche sort s'il est
/// vu ; une série à qui il ne reste qu'un épisode fait relire Ma liste (la carte change). Rend le
/// sort constaté ; `None` : pas dans Ma liste, ou Jellyfin muet.
pub async fn after_watched(context: &CoreContext, item_id: &str) -> Option<WatchlistFate> {
    let remote = Remote::open(context).ok()?;
    let item = fetch_item(&remote, item_id).await?;
    let target_id = list_target(&item).to_owned();
    let target = if target_id == item.id {
        Some(item)
    } else {
        fetch_item(&remote, &target_id).await
    };
    let target = target.filter(in_watchlist)?;
    let series = target.r#type == "Series";
    let fate = if series {
        series_fate_of(&remote, &target.id).await
    } else {
        Some(title_fate(&target))
    };
    context.with_state(|memory: &mut WatchlistMemory| memory.fates.remove(&memory_key(&remote, &target.id)));
    match &fate {
        Some(WatchlistFate::Retire) if claim(context, &target.id) => {
            retire(context, &remote, &target.id, series).await;
            context.with_state(|memory: &mut WatchlistMemory| memory.retiring.remove(&target.id));
        }
        Some(WatchlistFate::ShowEpisode(_)) => tell_gesture(context, &remote.user_id, UserDataToggle::Watchlist),
        _ => {}
    }
    fate
}

/// Lance `after_watched` en fond (le geste a déjà répondu).
pub fn spawn_after_watched(context: &CoreContext, item_id: &str) {
    let (context, item_id) = (context.clone(), item_id.to_owned());
    context.tasks.clone().spawn(async move {
        after_watched(&context, &item_id).await;
    });
}

/// À l'AJOUT dans Ma liste : un titre déjà vu en entier repart de zéro (son « vu » retiré),
/// et le serveur oublie la remise automatique d'une série. Ne lève jamais.
pub async fn on_added(context: &CoreContext, remote: &Remote, item_id: &str) {
    let Some(item) = fetch_item(remote, item_id).await else {
        return;
    };
    let series = item.r#type == "Series";
    if series
        && remote.mode == SessionMode::Server
        && let Ok(tentacle) = context.tentacle()
    {
        let path = format!("{AUTO_RETIRED_PATH}/{item_id}");
        let _ = tentacle.write(HttpMethod::Delete, &path, None::<&()>).await;
    }
    let episodes = match series {
        true => available_episodes(remote, item_id).await.ok(),
        false => None,
    };
    if !watched_on_add(&item, episodes.as_deref()) {
        return;
    }
    let reset = JellyfinRequest::delete(remote.user_path(&format!("PlayedItems/{item_id}")));
    if remote.write(reset).await.is_ok() {
        context.with_state(|memory: &mut WatchlistMemory| memory.fates.remove(&memory_key(remote, item_id)));
        context.events.emit(&Event::Library(LibraryEvent::UserData {
            item_id: item_id.to_owned(),
            user_data: Some(toggle_patch(UserDataToggle::Played, false)),
            pending: false,
            failed: false,
        }));
        tell_gesture(context, &remote.user_id, UserDataToggle::Played);
    }
}

#[cfg(test)]
#[path = "watchlist_upkeep_tests.rs"]
mod tests;
