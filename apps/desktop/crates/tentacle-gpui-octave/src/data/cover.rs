//! LA POCHETTE ÉCLAIRE L'APP — les couleurs d'une page d'Octave : celles de SA pochette quand elle en a une
//! (un album, un artiste, une playlist), sinon celles du titre en cours, sinon le thème. Le reste suit par la
//! peau de l'app (`theme::film`) : textes, boutons, barre de lecture, lumières du fond.
//!
//! Et la couleur d'une pochette qui ne change pas la page (`skin`) : une carte de mix est le territoire de la
//! sienne. Une vignette de 64 suffit, lue UNE fois par pochette et retenue par le kit.
use std::collections::HashSet;

use gpui::{App, Global};
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::theme::{Skin, extract, film};

use super::art;
use crate::components::artwork;

const ARTWORK: u32 = 64;

#[derive(Default)]
struct Cover {
    /// La pochette que la page montre en grand.
    page: Option<String>,
    /// Celle du titre en cours.
    playing: Option<String>,
    /// Ce que l'app porte (l'adresse affichable ; `None` dedans : le thème) ; `None` dehors : rien encore.
    worn: Option<Option<String>>,
    /// Les couleurs demandées pour des cartes.
    asked: HashSet<String>,
}

impl Global for Cover {}

/// Une page d'Octave naît (la coquille vient de reposer le thème) ou Octave s'en va : tout se redira.
pub fn reset(cx: &mut App) {
    let cover = cx.default_global::<Cover>();
    (cover.page, cover.worn) = (None, None);
}

/// Au rendu d'une page qui a SA pochette.
pub fn of_page(artwork_url: Option<&str>, cx: &mut App) {
    if !page::speaks() || artwork_url.is_none() {
        return;
    }
    cx.default_global::<Cover>().page = artwork_url.map(str::to_owned);
    wear(cx);
}

/// Au rendu de la coquille d'Octave : le titre en cours.
pub fn of_player(artwork_url: Option<&str>, cx: &mut App) {
    if !page::speaks() {
        return;
    }
    cx.default_global::<Cover>().playing = artwork_url.map(str::to_owned);
    wear(cx);
}

fn wear(cx: &mut App) {
    let cover = cx.default_global::<Cover>();
    let target = match cover.page.clone().or_else(|| cover.playing.clone()) {
        // Une adresse pas encore connue est demandée : son arrivée redessine la page, qui redit sa pochette.
        Some(url) => match art::resolve(&artwork::sized(&url, ARTWORK), cx) {
            Some(shown) => Some(shown),
            None => return,
        },
        None => None,
    };
    let cover = cx.default_global::<Cover>();
    if cover.worn.as_ref() == Some(&target) {
        return;
    }
    cover.worn = Some(target.clone());
    // Après ce rendu : les couleurs ne changent jamais PENDANT que la page se dessine.
    cx.defer(move |cx| match target {
        Some(url) => film::show(Some(&url), cx),
        None => film::clear(cx),
    });
}

/// Les couleurs d'une pochette, sans changer celles de la page ; `None` tant qu'elles ne sont pas lues (la page
/// se redessine à leur arrivée).
pub fn skin(artwork_url: Option<&str>, cx: &mut App) -> Option<Skin> {
    let url = art::resolve(&artwork::sized(artwork_url?, ARTWORK), cx)?;
    if let Some(known) = extract::known(&url) {
        return Some(known);
    }
    if cx.default_global::<Cover>().asked.insert(url.clone()) {
        let reading = extract::of(&url, cx);
        cx.spawn(async move |cx| {
            if reading.await.is_some() {
                cx.update(crate::components::fade::poke);
            }
        })
        .detach();
    }
    None
}
