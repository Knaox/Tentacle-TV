//! Octave prend les couleurs de LA POCHETTE EN COURS — `glass/OctaveAmbient.tsx`, par la peau de la
//! « Mue » (`theme::film`) : la page, ses textes et les lumières du fond d'un seul geste. Sans titre :
//! le thème. Une vignette de 64 px suffit, lue UNE fois par pochette et retenue par le kit.
use gpui::{App, Global};
use tentacle_gpui_kit::theme::film;

use crate::components::artwork;
use crate::data::art;

/// La vignette lue (`TINT_ARTWORK_SIZE`).
const ARTWORK: u32 = 64;

/// Ce que la page suit (l'adresse affichable de la pochette, `None` dedans : aucun titre) ; `None`
/// dehors : rien encore (l'arrivée sur Octave, ou Octave quitté).
#[derive(Default)]
struct Followed(Option<Option<String>>);

impl Global for Followed {}

/// Au rendu de la coquille d'Octave : la page suit la pochette du titre en cours (`artwork_url`). Sans effet tant
/// que la pochette ne change pas ; une adresse pas encore connue est demandée (son arrivée redessine la coquille).
pub fn keep(artwork_url: Option<&str>, cx: &mut App) {
    let target = match artwork_url {
        Some(url) => match art::resolve(&artwork::sized(url, ARTWORK), cx) {
            Some(shown) => Some(shown),
            None => return,
        },
        None => None,
    };
    let followed = cx.default_global::<Followed>();
    if followed.0.as_ref() == Some(&target) {
        return;
    }
    followed.0 = Some(target.clone());
    // Après ce rendu : les couleurs ne changent jamais PENDANT que la coquille se dessine.
    cx.defer(move |cx| match target {
        Some(url) => film::show(Some(&url), cx),
        None => film::clear(cx),
    });
}

/// Octave arrive (la coquille de l'app vient de reposer le thème) ou s'en va : la pochette se redira.
pub fn reset(cx: &mut App) {
    cx.default_global::<Followed>().0 = None;
}
