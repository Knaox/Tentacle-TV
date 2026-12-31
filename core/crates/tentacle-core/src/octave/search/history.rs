//! L'HISTORIQUE DE LA RECHERCHE, tenu par le moteur (`useOctaveSearchHistory`, `searchHistoryActions.ts`) : celui du COMPTE
//! quand le serveur le garde (`music.searchHistory` : le bureau, le web et le téléphone voient les mêmes), sinon celui de
//! l'appareil. L'appareil en garde toujours un MIROIR : il s'affiche avant la réponse du serveur, et hors ligne. À la
//! première lecture du compte, l'historique de l'appareil lui est versé, une seule fois.
//!
//! Chaque geste se voit tout de suite, part au serveur, et sa réponse fait foi, sauf si un autre geste l'a suivi : sa réponse
//! à lui dira la suite.

use serde_json::{Value, json};

use super::listens;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::freshness::Subject;
use crate::octave::net::{self, MusicCall};
use crate::octave::rows::undressed;
use crate::octave::search_history::{
    MUSIC_SEARCH_HISTORY_MAX, MusicSearchHistory, MusicSearchHistoryForget, MusicSearchQueryEntry,
    MusicSearchTrackEntry, forget_in_search_history, merge_search_history, normalize_search_query,
    search_track_snapshot,
};
use crate::octave::search_history_device::{
    DEVICE_QUERIES_MAX, RECENT_MUSIC_SEARCHES_KEY, RECENT_SEARCH_TRACKS_KEY, SEARCH_HISTORY_SYNCED_KEY,
    read_device_search_history,
};
use crate::octave::track::Track;

#[derive(Default)]
struct Book {
    /// Ce qui se montre ; `None` : pas encore lu.
    shown: Option<MusicSearchHistory>,
    /// Avance à chaque geste : une réponse partie avant lui ne vaut plus.
    turn: u64,
    reading: bool,
}

/// Une autre séance.
pub(crate) fn forget_account(context: &CoreContext) {
    context.with_state(|book: &mut Book| {
        *book = Book {
            turn: book.turn + 1,
            ..Book::default()
        };
    });
}

/// Le compte garde-t-il l'historique ?
pub(super) fn in_account(context: &CoreContext) -> bool {
    let has = |capability: &str| context.capabilities.server_has(capability);
    has("music.library") && has("music.searchHistory")
}

async fn on_device(context: &CoreContext) -> MusicSearchHistory {
    let store = &context.services.store;
    let queries = store.get(RECENT_MUSIC_SEARCHES_KEY).await.ok().flatten();
    let tracks = store.get(RECENT_SEARCH_TRACKS_KEY).await.ok().flatten();
    #[allow(clippy::cast_precision_loss)]
    let now = context.now_ms() as f64;
    read_device_search_history(queries.as_deref(), tracks.as_deref(), now)
}

/// Ce qui se montre maintenant : le dernier état connu, sinon le miroir de l'appareil.
pub(super) async fn shown(context: &CoreContext) -> MusicSearchHistory {
    if let Some(shown) = context.read_state(|book: &Book| book.shown.clone()) {
        return shown;
    }
    let device = on_device(context).await;
    context.with_state(|book: &mut Book| book.shown.get_or_insert(device).clone())
}

/// Montre cet historique, et le range sur l'appareil (huit recherches en texte seul, la forme d'avant).
async fn show(context: &CoreContext, history: &MusicSearchHistory) {
    context.with_state(|book: &mut Book| book.shown = Some(history.clone()));
    let store = &context.services.store;
    let queries: Vec<&str> = history
        .queries
        .iter()
        .take(DEVICE_QUERIES_MAX)
        .map(|entry| entry.text.as_str())
        .collect();
    let tracks: Vec<&MusicSearchTrackEntry> = history.tracks.iter().take(MUSIC_SEARCH_HISTORY_MAX).collect();
    // Un stockage plein ou refusé : la page marche quand même.
    let _ = store.set_json(RECENT_MUSIC_SEARCHES_KEY, &queries).await;
    let _ = store.set_json(RECENT_SEARCH_TRACKS_KEY, &tracks).await;
}

fn read_history(answer: Value) -> Option<MusicSearchHistory> {
    serde_json::from_value(answer).ok()
}

async fn from_account(context: &CoreContext) -> Result<Value, Refusal> {
    let store = &context.services.store;
    let synced = store.get(SEARCH_HISTORY_SYNCED_KEY).await.ok().flatten().as_deref() == Some("true");
    let mut told = None;
    if !synced {
        let device = on_device(context).await;
        if !device.queries.is_empty() || !device.tracks.is_empty() {
            let body = json!(device);
            // Refusé (hors ligne) : rien n'est marqué, le prochain passage réessaie.
            told = Some(net::run(context, MusicCall::SearchHistoryAdd { body }).await?);
        }
        let _ = store.set_json(SEARCH_HISTORY_SYNCED_KEY, &true).await;
    }
    match told {
        Some(told) => Ok(told),
        None => net::run(context, MusicCall::SearchHistory).await,
    }
}

fn turn(context: &CoreContext) -> u64 {
    context.read_state(|book: &Book| book.turn)
}

/// La recherche vide s'ouvre : le compte dit la suite, sans la faire attendre. Un écran ne se relit que s'il change.
pub(super) fn refresh(context: &CoreContext) {
    let starts =
        in_account(context) && context.with_state(|book: &mut Book| !std::mem::replace(&mut book.reading, true));
    if !starts {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        let before = turn(&task);
        let told = from_account(&task).await.ok().and_then(read_history);
        task.with_state(|book: &mut Book| book.reading = false);
        let Some(told) = told.filter(|_| turn(&task) == before) else {
            return;
        };
        if shown(&task).await != told {
            show(&task, &told).await;
            crate::freshness::stale::say_changed(&task, &[Subject::MusicSearches]);
        }
    });
}

/// Le geste se voit, puis part au compte.
async fn put(context: &CoreContext, next: MusicSearchHistory, call: MusicCall) {
    let mine = context.with_state(|book: &mut Book| {
        book.turn += 1;
        book.turn
    });
    show(context, &next).await;
    if !in_account(context) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        // Un refus est oublié : la prochaine lecture rétablit l'état du compte.
        let told = net::run(&task, call).await.ok().and_then(read_history);
        let Some(told) = told.filter(|_| turn(&task) == mine) else {
            return;
        };
        if shown(&task).await != told {
            show(&task, &told).await;
            crate::freshness::stale::say_changed(&task, &[Subject::MusicSearches]);
        }
    });
}

async fn add(context: &CoreContext, entry: MusicSearchHistory) {
    let next = merge_search_history(&shown(context).await, &entry, MUSIC_SEARCH_HISTORY_MAX);
    let body = json!(entry);
    put(context, next, MusicCall::SearchHistoryAdd { body }).await;
}

/// Une recherche validée ; trop courte, elle ne se note pas.
pub async fn remember_query(context: &CoreContext, text: &str) {
    if let Some(text) = normalize_search_query(Some(&Value::from(text))) {
        let at = Value::from(context.now_ms());
        let queries = vec![MusicSearchQueryEntry { text, at }];
        add(
            context,
            MusicSearchHistory {
                queries,
                ..Default::default()
            },
        )
        .await;
    }
}

/// Un titre LANCÉ depuis des résultats.
pub(super) async fn remember_track(context: &CoreContext, track: &Value) {
    let track = undressed(track);
    let Some(snapshot) = search_track_snapshot(Some(&track)) else {
        return;
    };
    let tracks = vec![MusicSearchTrackEntry {
        track: Track(snapshot.clone()),
        at: Value::from(context.now_ms()),
    }];
    add(
        context,
        MusicSearchHistory {
            tracks,
            ..Default::default()
        },
    )
    .await;
    crate::freshness::stale::say_changed(context, &[Subject::MusicSearches]);
}

/// Oublier une recherche, c'est aussi oublier ce qu'elle a fait écouter ; oublier un titre ; ou tout.
pub async fn forget(context: &CoreContext, what: MusicSearchHistoryForget) {
    let now = shown(context).await;
    match &what {
        MusicSearchHistoryForget::Query { text } => listens::forget_queries(context, std::slice::from_ref(text)).await,
        MusicSearchHistoryForget::All => {
            let all: Vec<String> = now.queries.iter().map(|entry| entry.text.clone()).collect();
            listens::forget_queries(context, &all).await;
        }
        MusicSearchHistoryForget::Track { .. } => {}
    }
    let body = json!(what);
    let next = forget_in_search_history(&now, &what);
    put(context, next, MusicCall::SearchHistoryForget { body }).await;
}
