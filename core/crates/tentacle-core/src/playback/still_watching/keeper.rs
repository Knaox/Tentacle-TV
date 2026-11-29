//! Le RÉGLAGE de « Vous regardez encore ? » tenu par le cœur — ce que
//! `useStillWatchingSettings` (api-client) et le magasin de module tenaient :
//! la copie locale relue du stockage de l'app, l'écriture optimiste poussée
//! au compte, la relecture bornée, et le silence face à un serveur d'avant.
//!
//! La règle est celle de `store.rs`, inchangée ; ici, le stockage
//! (`STILL_WATCHING_CACHE_KEY`, même clé, même texte) et le réseau. Le
//! réglage du compte passe par la mécanique des préférences du compte
//! (`accounts`) : la route `/api/preferences/still-watching` du serveur
//! Tentacle, comme aujourd'hui — et, en direct, le rangement du compte chez
//! Jellyfin, dans la forme de la route.
//!
//! Qui sait la fonction : avec un serveur, celui qui DÉCLARE
//! `playback.stillWatching` (rien tant que sa configuration n'a pas répondu ;
//! un serveur d'avant l'éteint, copie comprise) ; en direct, le cœur lui-même.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::resync::should_resync_still_watching;
use super::settings::StillWatchingSettings;
use super::store::{
    STILL_WATCHING_CACHE_KEY, StillWatchingResyncStep, StillWatchingSnapshot, StillWatchingStore,
    still_watching_cache_json,
};
use super::trial_keeper::PlaybackStillWatchingTrialSeat;
use crate::accounts::pref_shapes::STILL_WATCHING;
use crate::accounts::{read_shaped_pref, write_shaped_pref};
use crate::context::CoreContext;
use crate::door::Event;
use crate::playback::PlaybackEvent;
use crate::session::SessionMode;

/// La capacité du serveur Tentacle qui porte le réglage du compte.
const SERVER_CAPABILITY: &str = "playback.stillWatching";

/// Le réglage tel qu'un écran le lit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaybackStillWatchingView {
    /// La copie locale a été prouvée par le compte : le minuteur peut tourner.
    pub supported: bool,
    pub settings: StillWatchingSettings,
    /// La fonction existe ICI et MAINTENANT : l'écran de réglages peut la
    /// montrer. Faux tant que ce n'est pas su.
    pub available: bool,
}

/// Ce qu'une écriture a donné.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaybackStillWatchingWrite {
    pub supported: bool,
    pub settings: StillWatchingSettings,
    pub available: bool,
    /// Le compte a pris l'écriture ; sinon elle repartira à la prochaine relecture.
    pub pushed: bool,
}

/// « Vous regardez encore ? » dans le cœur : une case (`context.with_state`).
#[derive(Default)]
pub struct PlaybackStillWatching {
    /// La copie locale ; rien tant que le stockage de l'app n'a pas été lu.
    store: Option<StillWatchingStore>,
    /// L'heure de la dernière relecture du compte ; 0 : jamais.
    last_resync: f64,
    pub(super) trial: PlaybackStillWatchingTrialSeat,
}

/// La fonction existe-t-elle ici ? `None` : pas encore su (le serveur n'a pas
/// dit ce qu'il sait faire, ou personne n'est connecté) — rien ne bouge.
fn availability(context: &CoreContext) -> Option<bool> {
    match context.session.mode()? {
        SessionMode::Direct => Some(true),
        SessionMode::Server => context
            .capabilities
            .known()
            .then(|| context.capabilities.server_has(SERVER_CAPABILITY)),
    }
}

/// La copie locale, lue du stockage de l'app à la première demande. Une
/// lecture qui échoue vaut « rien de stocké ».
async fn loaded(context: &CoreContext) -> StillWatchingSnapshot {
    let known =
        context.read_state(|state: &PlaybackStillWatching| state.store.as_ref().map(StillWatchingStore::read_snapshot));
    if let Some(snapshot) = known {
        return snapshot;
    }
    let raw = context
        .services
        .store
        .get(STILL_WATCHING_CACHE_KEY)
        .await
        .ok()
        .flatten();
    context.with_state(|state: &mut PlaybackStillWatching| {
        state
            .store
            .get_or_insert_with(|| StillWatchingStore::new(raw.as_deref()))
            .read_snapshot()
    })
}

/// Un geste sur le magasin (déjà lu) ; ce qu'il rend à écrire est écrit, et dit.
async fn change<R>(context: &CoreContext, act: impl FnOnce(&mut StillWatchingStore) -> (R, Option<String>)) -> R {
    let (result, write) = context.with_state(|state: &mut PlaybackStillWatching| {
        let store = state.store.get_or_insert_with(|| StillWatchingStore::new(None));
        act(store)
    });
    if let Some(text) = write {
        // Stockage indisponible : le réglage vaut pour cette session.
        let _ = context.services.store.set(STILL_WATCHING_CACHE_KEY, &text).await;
        context
            .events
            .emit(&Event::Playback(PlaybackEvent::StillWatchingSettings(view(context))));
    }
    result
}

fn view(context: &CoreContext) -> PlaybackStillWatchingView {
    let snapshot = context.read_state(|state: &PlaybackStillWatching| {
        state.store.as_ref().map_or_else(
            || StillWatchingStore::new(None).read_snapshot(),
            StillWatchingStore::read_snapshot,
        )
    });
    PlaybackStillWatchingView {
        supported: snapshot.supported,
        settings: snapshot.settings,
        available: availability(context) == Some(true),
    }
}

/// Le corps du `PUT` : `JSON.stringify(settings)`, relu.
fn settings_body(settings: StillWatchingSettings) -> Value {
    let cache = still_watching_cache_json(&StillWatchingSnapshot {
        supported: true,
        settings,
    });
    serde_json::from_str::<Value>(&cache)
        .ok()
        .and_then(|cache| cache.get("settings").cloned())
        .unwrap_or(Value::Null)
}

/// Pousse le réglage au compte ; vrai s'il l'a pris.
async fn push(context: &CoreContext, settings: StillWatchingSettings) -> bool {
    write_shaped_pref(context, &STILL_WATCHING, &settings_body(settings))
        .await
        .is_ok()
}

/// Relit le compte (`resync`) : l'écriture en attente d'abord, sinon la lecture.
async fn resync(context: &CoreContext) {
    let step = context.with_state(|state: &mut PlaybackStillWatching| {
        state
            .store
            .get_or_insert_with(|| StillWatchingStore::new(None))
            .resync_step()
    });
    match step {
        StillWatchingResyncStep::Push { settings } => {
            let ok = push(context, settings).await;
            change(context, |store| ((), store.resync_pushed(ok))).await;
        }
        StillWatchingResyncStep::Read => {
            // Hors ligne (ou refusé) : la copie locale reste la vérité du moment.
            let raw = read_shaped_pref(context, &STILL_WATCHING).await.ok();
            change(context, |store| ((), store.resync_read(raw.as_ref()))).await;
        }
    }
}

/// Le réglage, tel que la copie locale le dit — sans réseau.
pub async fn still_watching_settings(context: &CoreContext) -> PlaybackStillWatchingView {
    loaded(context).await;
    view(context)
}

/// Aligne la copie locale sur le compte — ce que fait un écran en se montant :
/// éteinte face à un serveur qui ne déclare pas la fonction, relue (au plus
/// une fois par demi-minute une fois prouvée) face à un qui la déclare.
/// `force` : un autre appareil du compte vient de changer le réglage.
pub async fn sync_still_watching(context: &CoreContext, force: bool) -> PlaybackStillWatchingView {
    let snapshot = loaded(context).await;
    match availability(context) {
        Some(false) => change(context, |store| ((), store.mark_unsupported())).await,
        Some(true) => {
            let now = context.now_ms() as f64;
            let last = context.read_state(|state: &PlaybackStillWatching| state.last_resync);
            if force || should_resync_still_watching(snapshot.supported, last, now) {
                context.with_state(|state: &mut PlaybackStillWatching| state.last_resync = now);
                resync(context).await;
            }
        }
        None if force => {
            context.with_state(|state: &mut PlaybackStillWatching| state.last_resync = context.now_ms() as f64);
            resync(context).await;
        }
        None => {}
    }
    view(context)
}

/// Écriture optimiste : la copie locale change tout de suite (et le dit), le
/// compte suit ; une écriture qu'il n'a pas prise repart à la relecture.
pub async fn set_still_watching(context: &CoreContext, patch: &Value) -> PlaybackStillWatchingWrite {
    loaded(context).await;
    let settings = change(context, |store| {
        let outcome = store.set(patch);
        (outcome.push, outcome.write)
    })
    .await;
    let pushed = push(context, settings).await;
    context.with_state(|state: &mut PlaybackStillWatching| {
        if let Some(store) = state.store.as_mut() {
            store.write_settled(pushed);
        }
    });
    let view = view(context);
    PlaybackStillWatchingWrite {
        supported: view.supported,
        settings: view.settings,
        available: view.available,
        pushed,
    }
}

/// La copie locale a pu changer ailleurs (Android TV : après l'hydratation du
/// stockage natif) : la relire.
pub async fn rehydrate_still_watching(context: &CoreContext) -> PlaybackStillWatchingView {
    let raw = context
        .services
        .store
        .get(STILL_WATCHING_CACHE_KEY)
        .await
        .ok()
        .flatten();
    let created = context.with_state(|state: &mut PlaybackStillWatching| {
        let fresh = state.store.is_none();
        state
            .store
            .get_or_insert_with(|| StillWatchingStore::new(raw.as_deref()));
        fresh
    });
    if !created {
        change(context, |store| ((), store.rehydrate(raw.as_deref()))).await;
    }
    view(context)
}

/// Le réglage que le minuteur applique maintenant, et s'il tourne.
pub(super) async fn timer_settings(context: &CoreContext) -> (bool, StillWatchingSettings) {
    let snapshot = loaded(context).await;
    (snapshot.supported && snapshot.settings.enabled, snapshot.settings)
}
