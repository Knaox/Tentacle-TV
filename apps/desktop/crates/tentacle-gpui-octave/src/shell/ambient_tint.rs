//! Le fond d'ambiance d'Octave TEINTÉ PAR LA POCHETTE EN COURS — `glass/OctaveAmbient.tsx` : les deux teintes de
//! la pochette prennent la place de deux taches du fond (règle du kit, `ambient::tints_from_pixels`, bornée pour
//! que le verre reste lisible). Sans titre, ou une pochette sans couleur : nos couleurs. Une vignette de 64 px,
//! réduite à 24 × 24 hors du fil de l'interface, lue UNE fois par pochette ; le fond ne se repeint qu'au
//! changement de pochette (la coquille de l'app le peint : une texture calculée une fois).

use std::collections::{HashMap, VecDeque};

use gpui::{App, Global};
use tentacle_gpui_kit::images;
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};

use crate::components::artwork;
use crate::data::art;

/// La vignette lue (`TINT_ARTWORK_SIZE`), puis réduite à ce côté.
const ARTWORK: u32 = 64;
const SIDE: u32 = 24;
/// Les pochettes déjà lues, quelques-unes au plus.
const KEPT: usize = 16;

#[derive(Default)]
struct Tinting {
    /// Ce que le fond suit (l'adresse affichable de la pochette, `None` : aucun titre) ; `None` dehors : rien
    /// encore (l'arrivée sur Octave, ou Octave quitté).
    applied: Option<Option<String>>,
    known: HashMap<String, Backdrop>,
    order: VecDeque<String>,
}

impl Global for Tinting {}

fn remember(url: String, backdrop: Backdrop, cx: &mut App) {
    let state = cx.default_global::<Tinting>();
    if state.order.len() >= KEPT
        && let Some(oldest) = state.order.pop_front()
    {
        state.known.remove(&oldest);
    }
    state.order.push_back(url.clone());
    state.known.insert(url.clone(), backdrop);
    // Seule la pochette du titre EN COURS teinte le fond, et seulement tant qu'Octave est là.
    if state.applied == Some(Some(url)) {
        ambient::set_backdrop(backdrop, cx);
    }
}

fn apply(target: Option<String>, cx: &mut App) {
    let Some(url) = target else {
        ambient::set_backdrop(Backdrop::Ours, cx);
        return;
    };
    if let Some(backdrop) = cx.default_global::<Tinting>().known.get(&url).copied() {
        ambient::set_backdrop(backdrop, cx);
        return;
    }
    let pixels = images::pixels(&url, SIDE, cx);
    cx.spawn(async move |cx| {
        let backdrop = pixels
            .await
            .and_then(|rgba| ambient::tints_from_pixels(rgba.as_chunks::<4>().0, SIDE as usize))
            .map_or(Backdrop::Ours, Backdrop::Tinted);
        cx.update(|cx| remember(url, backdrop, cx));
    })
    .detach();
}

/// Au rendu de la coquille d'Octave : le fond suit la pochette du titre en cours (`artwork_url`). Sans effet tant
/// que la pochette ne change pas ; une adresse pas encore connue est demandée (son arrivée redessine la coquille).
pub fn keep(artwork_url: Option<&str>, cx: &mut App) {
    let target = match artwork_url {
        Some(url) => match art::resolve(&artwork::sized(url, ARTWORK), cx) {
            Some(shown) => Some(shown),
            None => return,
        },
        None => None,
    };
    let state = cx.default_global::<Tinting>();
    if state.applied.as_ref() == Some(&target) {
        return;
    }
    state.applied = Some(target.clone());
    // Après ce rendu : le fond de la coquille ne change jamais PENDANT qu'elle se dessine.
    cx.defer(move |cx| apply(target, cx));
}

/// Octave arrive (la coquille de l'app vient de reposer nos couleurs) ou s'en va : le fond se reprendra.
pub fn reset(cx: &mut App) {
    cx.default_global::<Tinting>().applied = None;
}
