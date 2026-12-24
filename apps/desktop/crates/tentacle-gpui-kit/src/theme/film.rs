//! LE FILM À L'ÉCRAN : ce qu'une page appelle pour prendre ses couleurs — la peau, les textes, les
//! boutons, les lumières du fond, d'un seul geste.
//!
//! ```ignore
//! film::show(view.backdrop_url.as_deref(), cx);   // à chaque rendu : ne coûte rien deux fois
//! film::clear(cx);                                // plus de film (la coquille : à chaque navigation)
//! ```
//! La peau d'une image déjà vue se pose tout de suite, AVANT même que l'image soit là ; sinon elle
//! arrive avec elle, et la page garde ce qu'elle porte en attendant. La coquille retire le film à
//! chaque navigation, juste avant de construire la page : d'une fiche à l'autre, rien ne repasse
//! par le thème si la nouvelle dit son film en naissant.
use std::time::Duration;

use gpui::{App, AsyncApp, Global, Task};

use super::skin::Skin;
use super::{extract, live};
use crate::paint::frost;
use crate::{page, ribbon};

/// Les images dont la page a pris (ou va prendre) les couleurs, dans l'ordre.
#[derive(Default)]
struct Claim {
    urls: Vec<String>,
    /// La lecture en route : lâchée, elle s'arrête.
    _reading: Option<Task<()>>,
}

impl Global for Claim {}

/// Les reprises d'une image qui n'est pas venue, et l'attente après chacune.
const RETRIES: [Duration; 3] = [Duration::from_millis(900), Duration::from_secs(3), Duration::ZERO];

/// La page affichée montre ce film (l'adresse de son décor, de son affiche, d'une pochette) ;
/// `None` : pas encore d'image, rien ne change.
pub fn show(url: Option<&str>, cx: &mut App) {
    show_any(&[url], cx);
}

/// De même, avec des images de repli : la première qui donne une couleur l'emporte. Le décor, puis
/// l'affiche : `film::show_any(&[view.backdrop.as_deref(), view.poster.as_deref()], cx)`. Un décor presque sans
/// couleur garde son fond, et l'affiche lui prête la sienne (`Skin::voiced_by`) : celle de Mr. Robot est rouge.
pub fn show_any(urls: &[Option<&str>], cx: &mut App) {
    let urls: Vec<&str> = urls.iter().flatten().copied().collect();
    let Some(first) = urls.first().filter(|_| page::speaks()) else {
        return;
    };
    if cx.default_global::<Claim>().urls == urls {
        return;
    }
    // Une page qui passe sous la colonne : l'image s'y devine (`paint::frost`).
    let under = page::bleeds() && !page::flat_scene();
    let known = extract::known(first).filter(|_| !under || ribbon::knows_picture(first));
    let voice = urls[1..].iter().find_map(|url| extract::known(url));
    let urls: Vec<String> = urls.into_iter().map(str::to_owned).collect();
    let reading = match known {
        Some(skin) => {
            wear(&urls[0], Some(skin.voiced_by(voice)), under, cx);
            let pale = skin.is_pale() && voice.is_none() && urls.len() > 1;
            pale.then(|| {
                let urls = urls.clone();
                cx.spawn(async move |cx| lend(&urls, 0, skin, under, cx).await)
            })
        }
        None => {
            let urls = urls.clone();
            // Lâchée par une autre demande, la tâche s'arrête : seule la dernière parle.
            Some(cx.spawn(async move |cx| {
                for wait in RETRIES {
                    for (rank, url) in urls.iter().enumerate() {
                        if let Some(skin) = cx.update(|cx| extract::read(url, cx)).await {
                            // Ses couleurs tout de suite ; celle de l'affiche, s'il lui en faut une, dès qu'elle est là.
                            let voice = urls[rank + 1..].iter().find_map(|url| extract::known(url));
                            cx.update(|cx| wear(url, Some(skin.voiced_by(voice)), under, cx));
                            if skin.is_pale() && voice.is_none() {
                                lend(&urls, rank, skin, under, cx).await;
                            }
                            return;
                        }
                    }
                    cx.update(|cx| wear(&urls[0], None, under, cx));
                    // Une image qui n'est pas venue (réseau lent, adresse pas encore prête) : on y revient.
                    cx.background_executor().timer(wait).await;
                }
            }))
        }
    };
    *cx.default_global::<Claim>() = Claim {
        urls,
        _reading: reading,
    };
}

/// L'image `rank` est presque sans couleur : la première des suivantes qui se lit lui prête la sienne.
async fn lend(urls: &[String], rank: usize, skin: Skin, under: bool, cx: &mut AsyncApp) {
    for url in &urls[rank + 1..] {
        if let Some(voice) = cx.update(|cx| extract::read(url, cx)).await {
            cx.update(|cx| wear(&urls[rank], Some(skin.voiced_by(Some(voice))), under, cx));
            return;
        }
    }
}

fn wear(url: &str, skin: Option<Skin>, under: bool, cx: &mut App) {
    live::set_film(skin, cx);
    frost::set_picture(ribbon::matter_of(url).filter(|_| under), cx);
}

/// Une peau déjà connue de la page (une teinte choisie, un spectre survolé). Celle du THÈME n'est pas un film :
/// c'est le thème à pleine voix, et ses boutons gardent le rose de la maison.
pub fn show_skin(skin: Skin, cx: &mut App) {
    if !page::speaks() {
        return;
    }
    *cx.default_global::<Claim>() = Claim::default();
    let theme = skin == live::theme();
    live::set_own(theme, cx);
    live::set_film((!theme).then_some(skin), cx);
}

/// Cette page porte le thème de l'utilisateur à PLEINE voix (Apparence, Famille, À propos), pas la version
/// discrète des pages sans film. À dire comme `show`, au constructeur ou au rendu ; oublié à la navigation ;
/// un film l'emporte.
pub fn own_theme(cx: &mut App) {
    if page::speaks() {
        live::set_own(true, cx);
    }
}

/// Plus de film à l'écran : l'app revient à son thème.
pub fn clear(cx: &mut App) {
    *cx.default_global::<Claim>() = Claim::default();
    live::set_own(false, cx);
    live::set_film(None, cx);
    frost::set_picture(None, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILM: Skin = Skin::new(208.0, 0.062, 32.0, 0.165, 0.72);

    #[gpui::test]
    fn a_page_without_an_image_yet_changes_nothing(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            show_skin(FILM, cx);
            show(None, cx);
            assert_eq!(live::film(), Some(FILM));
            clear(cx);
            assert_eq!(live::film(), None);
            // Une page qui s'en va ne rend pas ses couleurs à celle qui arrive.
            page::in_silence(page::Place::default(), false, || show_skin(FILM, cx));
            assert_eq!(live::film(), None);
        });
    }
}
