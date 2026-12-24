//! LE VOLET de la carte ouverte, à droite de son affiche : le titre, les faits, les étoiles, le résumé, le
//! ruban, les gestes. Dessiné dans la portée de son film (`Scope::Film`) : tout y prend ses couleurs.
use gpui::{AnyElement, Div, Rgba, Window, div, prelude::*, px};
use tentacle_client::CardModel;

use crate::cards::markers::{format_community_rating, star_ink};
use crate::components::{Tone, tag, title};
use crate::ribbon::{Ribbon, RibbonSource};
use crate::theme::{self, Scope, ThemeMode, TitleSize};
use crate::title_logo::film_title;
use crate::{Icon, i18n, icon};

/// Les marges du volet (`.flap`).
pub const PAD: f32 = 18.0;
const TITLE: f32 = 27.0;
const LINE: f32 = 19.5;
/// Le plus haut qu'un logo de film y monte : deux lignes de titre.
const LOGO: f32 = 48.0;

/// Le fond de la carte ouverte (`--bg2`).
pub fn ground() -> Rgba {
    let p = theme::palette();
    match theme::mode() {
        ThemeMode::Dark => p.surface_2,
        ThemeMode::Light => p.surface_dropdown,
    }
}

/// « 2022 · 4 min · Animation ».
fn facts(card: &CardModel) -> String {
    let item = &card.item;
    let year = item.production_year.map(|year| year.to_string());
    let genre = item.genres.iter().flatten().next().cloned();
    let mut parts: Vec<String> = Vec::new();
    // Un épisode dit d'abord lequel.
    if item.r#type == "Episode" {
        parts.extend(card.episode_code.clone());
        parts.push(item.name.clone());
    } else {
        parts.extend(year);
        parts.extend(crate::cards::runtime(card));
        parts.extend(genre);
    }
    parts.join(" · ")
}

/// Ce que le volet montre.
pub struct FlapParts {
    pub name: String,
    /// Les faits d'un titre hors bibliothèque ; sinon ceux du modèle.
    pub facts: Option<String>,
    pub stars: Option<AnyElement>,
    /// La qualité et les langues (« 4K », « VF · EN »).
    pub chips: Vec<String>,
    pub gestures: Div,
}

/// La note publique, à la façon de la langue.
fn note(card: &CardModel) -> Option<String> {
    let note = card.markers.community_rating.filter(|note| *note > 0.0)?;
    let text = format_community_rating(note);
    Some(match i18n::current_lang() {
        i18n::Lang::Fr => text.replace('.', ","),
        i18n::Lang::En => text,
    })
}

/// Le titre tient-il sur une ligne de `room` ?
fn one_line(text: &str, room: f32, window: &Window) -> bool {
    let run = gpui::TextRun {
        len: text.len(),
        font: gpui::font(theme::FONT_TITLE).bold(),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window.text_system().layout_line(text, px(TITLE), &[run], None).width <= px(room)
}

/// Combien de lignes du résumé tiennent, le reste posé. PUR.
fn overview_lines(height: f32, title_lines: usize, stars: bool) -> usize {
    let title = title_lines as f32 * TITLE * 1.05;
    let stars = if stars { 28.0 } else { 0.0 };
    // Le titre, les faits (5 + 18), les marges du résumé (9 + 9), le ruban (8), les boutons (12 + 36).
    let taken = PAD * 2.0 + title + 23.0 + stars + 18.0 + 8.0 + 48.0;
    (((height - taken) / LINE).floor().max(0.0) as usize).min(5)
}

/// Où en est la bande-annonce de la carte.
#[derive(Clone, Copy, Debug)]
pub struct Film {
    /// L'image a cédé à la vidéo (0 à 1).
    pub playing: f32,
    /// Le titre et les gestes sont là (1), ou laissent la vidéo seule (0).
    pub awake: f32,
}

/// Le volet, dans `width` × `height`. Pendant la bande-annonce, la vidéo d'abord : ne restent que le titre et les
/// gestes, exactement où ils étaient ; rien n'est posé derrière eux.
pub fn flap(card: &CardModel, (width, height): (f32, f32), parts: FlapParts, film: Film, window: &Window) -> Div {
    let p = theme::palette();
    // Le coin du son est tenu dès le survol : le titre ne change jamais de largeur.
    let room = width - PAD * 2.0 - CORNER;
    // Un logo prend la place de deux lignes : il se lit mieux qu'à la hauteur d'une seule.
    let title_lines = if card.logo_url.is_none() && one_line(&parts.name, room - 2.0, window) {
        1
    } else {
        2
    };
    let heading = heading(card, &parts.name, (room, title_lines), film.playing);
    let told = parts.facts.unwrap_or_else(|| facts(card));
    let overview = card
        .item
        .overview
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    let extras = parts.stars.is_some() || !parts.chips.is_empty();
    let lines = overview_lines(height, title_lines, extras);
    // Sans résumé, le ruban garde l'air que le résumé lui donnait.
    let above = if overview.is_some() && lines > 0 { 3.0 } else { 12.0 };
    let picture = card.poster_url.as_deref().or(card.banner_url.as_deref());
    let started = card.progress_percent >= 1.0 && card.progress_percent < 100.0;
    let ribbon = Ribbon::new(RibbonSource::new(&card.item.id, picture));
    let ribbon = if started {
        ribbon.progress((card.progress_percent / 100.0) as f32)
    } else {
        ribbon
    };
    let told = div()
        .mt(px(5.0))
        .flex()
        .flex_none()
        .gap(px(8.0))
        .text_size(px(13.0))
        .line_height(px(18.0))
        .text_color(p.text_tertiary)
        .child(div().min_w_0().truncate().child(told))
        .children(note(card).map(|note| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.0))
                .child(icon(Icon::StarFill, px(12.0), star_ink()))
                .child(note)
        }));
    let extras = extras.then(|| {
        let chips = parts.chips.into_iter().map(|chip| tag(chip, Tone::Neutral));
        div()
            .mt(px(8.0))
            .h(px(20.0))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.0))
            .overflow_hidden()
            .children(parts.stars)
            .children(chips)
    });
    let overview = overview.filter(|_| lines > 0).map(|text| {
        div()
            .my(px(9.0))
            .flex_none()
            .text_size(px(13.5))
            .line_height(px(LINE))
            .text_color(p.text_secondary)
            .line_clamp(lines)
            .text_ellipsis()
            .child(text)
    });
    // Tout ceci cède la vue à la vidéo, sans rendre sa place ; à demi parti, il ne prend plus un clic.
    let words = div()
        .flex()
        .flex_col()
        .flex_none()
        .opacity(1.0 - film.playing)
        .when(film.playing > 0.5, |words| words.invisible())
        .child(told)
        .children(extras)
        .children(overview)
        .child(div().flex_none().w_full().mt(px(above)).child(ribbon));
    div()
        .w(px(width))
        .h(px(height))
        .p(px(PAD))
        .pb(px(16.0))
        .flex()
        .flex_col()
        .child(heading.opacity(film.awake))
        .child(words)
        .child(div().mt_auto().flex().opacity(film.awake).child(parts.gestures))
}

/// Le nom du film : son logo, ou son titre écrit. Sur la vidéo, le même à la même place, en blanc, une ombre serrée
/// sous les lettres.
fn heading(card: &CardModel, name: &str, (room, lines): (f32, usize), playing: f32) -> Div {
    let written = |ink: Rgba| {
        title(name.to_owned(), TitleSize::D3)
            .max_width(px(room))
            .lines(lines)
            .color(ink)
    };
    let of = |id: &'static str, written: AnyElement| {
        film_title(id, name.to_owned(), card.logo_url.as_deref(), written)
            .like(TitleSize::D3)
            .room(px(room))
            .max_height(px(LOGO))
    };
    let rest = of("card.flap", written(theme::palette().text_primary).into_any_element());
    let over = (playing > 0.001).then(|| {
        theme::scoped(Scope::Video, || {
            let shade = SHADE.iter().map(|&(x, y, alpha)| {
                div()
                    .absolute()
                    .top(px(y))
                    .left(px(x))
                    .w_full()
                    .child(written(theme::hex_alpha(0x000000, alpha)))
            });
            // En colonne : la marge du titre ne se perd pas dans celle de sa boîte, et l'ombre tombe sous ses lettres.
            let words = div()
                .relative()
                .flex()
                .flex_col()
                .children(shade)
                .child(written(theme::hex(0xFFFFFF)));
            div()
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .opacity(playing)
                .child(of("card.flap.film", words.into_any_element()))
        })
    });
    // Le titre au repos tient la place, et s'efface à mesure.
    div()
        .relative()
        .flex_none()
        .child(div().opacity(1.0 - playing).child(rest))
        .children(over)
}

/// L'ombre des lettres : des copies noires, serrées, plus bas que haut. GPUI n'a pas d'ombre de texte.
const SHADE: [(f32, f32, f32); 7] = [
    (0.0, 1.0, 0.45),
    (0.0, 2.0, 0.3),
    (-1.0, 0.5, 0.3),
    (1.0, 0.5, 0.3),
    (-1.5, 2.0, 0.16),
    (1.5, 2.0, 0.16),
    (0.0, 3.5, 0.16),
];

/// La place du bouton du son au coin de la carte, prise sur la largeur du titre.
const CORNER: f32 = 34.0;

/// Le voile qui découvre le volet pendant que la carte s'élargit : il paraît après elle (`.12s`).
pub fn reveal(open: f32) -> f32 {
    ((open - 0.35) / 0.5).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_title_costs_lines_of_the_overview_never_a_button() {
        assert_eq!(overview_lines(267.0, 1, false), 5);
        assert_eq!(overview_lines(267.0, 2, true), 2);
        // Les plus petites cartes : le titre et les gestes d'abord.
        assert_eq!(overview_lines(180.0, 2, true), 0);
    }

    #[test]
    fn the_flap_appears_once_the_card_has_grown() {
        assert_eq!(reveal(0.2), 0.0);
        assert_eq!(reveal(1.0), 1.0);
    }
}
