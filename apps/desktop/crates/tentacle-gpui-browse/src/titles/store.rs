//! CE QUE L'APP SAIT des titres hors bibliothèque qu'elle montre — `useExternalTitleState`,
//! `useExternalTitleActions` : une seule mémoire pour toutes les pages (« Pour vous », l'accueil,
//! la saga d'une fiche), lue au dessin, remplie par lots :
//!
//! - l'ÉTAT que l'extension donne de chaque titre (« movie:603 ») : sa pastille, son offre de
//!   demande, sa page — demandé une fois par titre ;
//! - le SURVOL que le moteur rend pour chaque variante (`externalCardOverlay`) — une fois ;
//! - les MARQUES posées d'ici (Ma liste à l'arrivée, J'aime) et la NOTE du compte, lue au premier
//!   survol d'un titre.
//!
//! Une page qui la lit s'y abonne (`observe`) : chaque arrivée la redessine. On ne la lit au
//! dessin que par `try_global` (une écriture réveille les abonnés).
use std::collections::{BTreeMap, HashMap, HashSet};

use gpui::{App, Context, Global, Subscription};
use tentacle_client::{ExternalCardOverlay, ExternalCardVariant, MarkKind, TitleState};
use tentacle_gpui_kit::{engine, i18n, session};

use super::ask;

#[derive(Default)]
pub struct TitleStore {
    states: BTreeMap<String, TitleState>,
    asked: HashSet<String>,
    /// Ceux dont la réponse est là, même vide.
    answered: HashSet<String>,
    /// `[affiche, recommandation]`, rendus par le moteur.
    overlays: Option<[ExternalCardOverlay; 2]>,
    overlays_asked: bool,
    /// `[Ma liste à l'arrivée, J'aime]` tels que les gestes d'ici les ont laissés.
    marks: HashMap<String, [bool; 2]>,
    scores: HashMap<String, Option<u8>>,
    /// La séance dont tout ceci vient (adresse du serveur, compte).
    owner: Option<String>,
}

impl Global for TitleStore {}

fn slot(variant: ExternalCardVariant) -> usize {
    match variant {
        ExternalCardVariant::Poster => 0,
        ExternalCardVariant::Reco => 1,
    }
}

fn owner_of(cx: &App) -> Option<String> {
    session::view(cx).map(|view| format!("{}|{}", view.server_url, view.user_id))
}

/// Un autre serveur ou un autre compte : ce qu'on savait des titres ne vaut plus (état, offre, marques).
pub fn install(cx: &mut App) {
    session::observe_app(cx, |cx| {
        let owner = owner_of(cx);
        if cx.try_global::<TitleStore>().is_some_and(|store| store.owner != owner) {
            cx.set_global(TitleStore {
                owner,
                ..TitleStore::default()
            });
        }
    });
}

/// La page `view` se redessine à chaque arrivée.
pub fn observe<V: 'static>(cx: &mut Context<V>) -> Subscription {
    cx.observe_global::<TitleStore>(|_, cx| cx.notify())
}

pub fn state<'a>(key: &str, cx: &'a App) -> Option<&'a TitleState> {
    cx.try_global::<TitleStore>()?.states.get(key)
}

pub fn overlay(variant: ExternalCardVariant, cx: &App) -> Option<&ExternalCardOverlay> {
    Some(&cx.try_global::<TitleStore>()?.overlays.as_ref()?[slot(variant)])
}

pub fn marks(key: &str, cx: &App) -> [bool; 2] {
    cx.try_global::<TitleStore>()
        .and_then(|store| store.marks.get(key).copied())
        .unwrap_or_default()
}

pub fn score(key: &str, cx: &App) -> Option<u8> {
    cx.try_global::<TitleStore>()?.scores.get(key).copied().flatten()
}

/// L'extension a-t-elle répondu de ce titre ? Sans réponse, on ne dit pas qu'il est introuvable.
pub fn answered(key: &str, cx: &App) -> bool {
    cx.try_global::<TitleStore>()
        .is_some_and(|store| store.answered.contains(key))
}

/// Redemande l'état de ces titres : une recherche neuve veut celui d'aujourd'hui, pas celui de ce matin.
pub fn relearn(keys: Vec<String>, cx: &mut App) {
    if cx.has_global::<TitleStore>() {
        let store = cx.default_global::<TitleStore>();
        for key in &keys {
            store.asked.remove(key);
        }
    }
    want(keys, cx);
}

/// Demande ce qui manque de ces titres : leur état, et le survol des variantes (une fois).
pub fn want(keys: impl IntoIterator<Item = String>, cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    // Lue d'abord SANS écrire : une écriture réveille les pages abonnées, qui redemanderaient.
    let keys: Vec<String> = match cx.try_global::<TitleStore>() {
        Some(store) if store.overlays_asked => keys.into_iter().filter(|key| !store.asked.contains(key)).collect(),
        _ => keys.into_iter().collect(),
    };
    if keys.is_empty() && cx.try_global::<TitleStore>().is_some_and(|store| store.overlays_asked) {
        return;
    }
    let owner = owner_of(cx);
    let store = cx.default_global::<TitleStore>();
    store.owner = owner;
    let missing: Vec<String> = keys.into_iter().filter(|key| store.asked.insert(key.clone())).collect();
    let overlays = !std::mem::replace(&mut store.overlays_asked, true);
    let client = engine::client(cx);
    if overlays {
        let client = client.clone();
        cx.spawn(async move |cx| {
            let variants = [ExternalCardVariant::Poster, ExternalCardVariant::Reco];
            let Some(found) = ask::overlays(&client, &variants).await else {
                return;
            };
            let Ok::<[ExternalCardOverlay; 2], _>(found) = found.try_into() else {
                return;
            };
            cx.update(|cx| cx.default_global::<TitleStore>().overlays = Some(found));
        })
        .detach();
    }
    if missing.is_empty() {
        return;
    }
    let lang = i18n::current_lang().code();
    cx.spawn(async move |cx| {
        let states = ask::states(&client, missing.clone(), lang).await;
        cx.update(|cx| {
            let store = cx.default_global::<TitleStore>();
            store.answered.extend(missing);
            store.states.extend(states);
            // Une page qui ne s'y abonne pas (la saga d'une fiche, par l'emplacement du kit) se redessine aussi.
            cx.refresh_windows();
        });
    })
    .detach();
}

/// L'état rendu par l'extension après un geste (« Demandé ») remplace celui d'avant.
pub fn settle(key: String, state: Option<TitleState>, cx: &mut App) {
    let store = cx.default_global::<TitleStore>();
    if let Some(state) = state {
        store.states.insert(key, state);
    }
}

/// La note du compte, lue au premier survol d'un titre.
pub fn learn_score(key: &str, cx: &mut App) {
    if !engine::is_installed(cx)
        || cx
            .try_global::<TitleStore>()
            .is_some_and(|store| store.scores.contains_key(key))
    {
        return;
    }
    cx.default_global::<TitleStore>().scores.insert(key.to_owned(), None);
    let (client, key) = (engine::client(cx), key.to_owned());
    cx.spawn(async move |cx| {
        let score = ask::score(&client, key.clone()).await;
        cx.update(|cx| {
            cx.default_global::<TitleStore>().scores.insert(key, score.map(to_half));
        });
    })
    .detach();
}

fn to_half(score: f64) -> u8 {
    score.round().clamp(0.0, 10.0) as u8
}

/// Pose la note (le cran déjà posé la retire) ; elle se voit tout de suite, la réponse fait foi.
pub fn rate(key: &str, picked: u8, cx: &mut App) {
    let previous = score(key, cx);
    let next = (previous != Some(picked)).then_some(picked);
    cx.default_global::<TitleStore>().scores.insert(key.to_owned(), next);
    let (client, key) = (engine::client(cx), key.to_owned());
    cx.spawn(async move |cx| {
        let held = ask::rate(&client, key.clone(), next.map(f64::from)).await;
        cx.update(|cx| {
            let kept = held.map_or(previous, |held| held.map(to_half));
            cx.default_global::<TitleStore>().scores.insert(key, kept);
        });
    })
    .detach();
}

/// Bascule Ma liste à l'arrivée (`Watchlist`) ou J'aime (`Like`) : l'inverse se voit tout de suite,
/// le moteur lit le vrai sens au moment du geste et sa réponse fait foi.
pub fn toggle(key: &str, kind: MarkKind, cx: &mut App) {
    let index = usize::from(kind == MarkKind::Like);
    let store = cx.default_global::<TitleStore>();
    let marks = store.marks.entry(key.to_owned()).or_default();
    let before = marks[index];
    marks[index] = !before;
    let (client, key) = (engine::client(cx), key.to_owned());
    cx.spawn(async move |cx| {
        let on = ask::mark(&client, key.clone(), kind).await.unwrap_or(before);
        cx.update(|cx| {
            cx.default_global::<TitleStore>().marks.entry(key).or_default()[index] = on;
        });
    })
    .detach();
}
