//! LA RECHERCHE AVANT D'AVOIR CHERCHÉ (`searchHomeModel.ts`, `useSearchHomeSnapshot`) : ce qu'on a cherché, les titres choisis,
//! les pages consultées, et le « déjà écouté » relié à chaque recherche.
//!
//! Rien n'y apparaît ni ne s'y réordonne sous les yeux : les écoutes, les pages consultées et l'accueil sont lus UNE fois, à
//! l'arrivée (`arrival`, un nombre par ouverture) ; seules les recherches suivent les gestes.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::cards::{ListenedCard, listened_cards};
use super::{history, listens};
use crate::context::CoreContext;
use crate::octave::entity::last_home;
use crate::octave::entity::visits::owner_here;
use crate::octave::net::MusicCall;
use crate::octave::pages::visits::{RECENT_VISITS_KEY, recent_shelves, recent_visits};
use crate::octave::rows;
use crate::octave::search_history_device::{RECENT_QUERIES_SHOWN, RECENT_TRACKS_SHOWN};

/// Les ouvertures dont l'instantané est gardé.
const ARRIVALS_KEPT: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSearchHomeView")]
pub struct SearchHomeView {
    /// Les recherches récentes, la dernière d'abord.
    pub recents: Vec<String>,
    /// Les titres choisis dans des résultats.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Value>,
    /// L'historique est celui du compte : « Tout effacer » l'efface partout.
    pub in_account: bool,
    /// Les pages consultées, puis ce que le compte écoute ailleurs.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub albums: Vec<Value>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub artists: Vec<Value>,
    pub cards: Vec<ListenedCard>,
    /// Rien de tout cela.
    pub empty: bool,
}

/// Ce qui est lu une fois, à l'arrivée.
#[derive(Clone, Default)]
struct Snapshot {
    listens: Vec<Value>,
    history: Vec<Value>,
    albums: Vec<Value>,
    artists: Vec<Value>,
}

#[derive(Default)]
struct Arrivals(VecDeque<(u32, Snapshot)>);

pub(super) fn forget(context: &CoreContext) {
    context.with_state(|arrivals: &mut Arrivals| arrivals.0.clear());
}

/// Lu une fois par ouverture.
async fn snapshot(context: &CoreContext, arrival: u32) -> Snapshot {
    let kept = context.read_state(|arrivals: &Arrivals| {
        let mut all = arrivals.0.iter();
        all.find(|(known, _)| *known == arrival).map(|(_, kept)| kept.clone())
    });
    if let Some(kept) = kept {
        return kept;
    }
    let stored = context.services.store.get(RECENT_VISITS_KEY).await.ok().flatten();
    let visits = owner_here(context).map_or_else(Vec::new, |owner| recent_visits(stored.as_deref(), &owner));
    let home = last_home::known(context, |home| (home["recentlyPlayed"].clone(), home["forYou"].clone()));
    if home.is_none() {
        // Jamais lu : demandé pour la prochaine fois, rien n'apparaît sous les yeux.
        let task = context.clone();
        context.tasks.spawn(async move {
            let _ = rows::music_rows(&task, MusicCall::Home).await;
        });
    }
    let (played, for_you) = home.unwrap_or_default();
    let (albums, artists) = recent_shelves(&visits, Some(&for_you));
    let taken = Snapshot {
        listens: listens::read(context).await,
        history: match played {
            Value::Array(list) => list,
            _ => Vec::new(),
        },
        albums,
        artists,
    };
    context.with_state(|arrivals: &mut Arrivals| {
        arrivals.0.push_front((arrival, taken.clone()));
        arrivals.0.truncate(ARRIVALS_KEPT);
    });
    taken
}

/// La page, avant d'avoir cherché. Le compte dit la suite de son historique derrière elle.
pub async fn search_home(context: &CoreContext, arrival: u32) -> SearchHomeView {
    history::refresh(context);
    let taken = snapshot(context, arrival).await;
    let history = history::shown(context).await;
    let queries = history.queries.into_iter().take(RECENT_QUERIES_SHOWN);
    let recents: Vec<String> = queries.map(|entry| entry.text).collect();
    let cards = listened_cards(&recents, &taken.listens, &taken.history);
    let tracks = history.tracks.into_iter().take(RECENT_TRACKS_SHOWN);
    let tracks: Vec<Value> = tracks.map(|entry| Value::Object(entry.track.0)).collect();
    let empty = recents.is_empty()
        && tracks.is_empty()
        && cards.is_empty()
        && taken.albums.is_empty()
        && taken.artists.is_empty();
    // Rien de tout cela ne vient d'une liste du serveur : ses pochettes se préparent ici.
    let mut lists = json!({ "tracks": tracks, "albums": taken.albums, "artists": taken.artists, "cards": cards });
    rows::dressed(context, &mut lists);
    let mut list = |name: &str| match lists[name].take() {
        Value::Array(list) => list,
        _ => Vec::new(),
    };
    SearchHomeView {
        tracks: list("tracks"),
        albums: list("albums"),
        artists: list("artists"),
        cards: serde_json::from_value(Value::Array(list("cards"))).unwrap_or_default(),
        in_account: history::in_account(context),
        recents,
        empty,
    }
}
