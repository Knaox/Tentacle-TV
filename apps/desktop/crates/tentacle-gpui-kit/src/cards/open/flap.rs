//! LE VOLET de la carte ouverte, à droite de son affiche : le titre, les faits, les étoiles, le résumé, le
//! ruban, les gestes. Dessiné dans la portée de son film (`Scope::Film`) : tout y prend ses couleurs.
use gpui::{AnyElement, Div, Rgba, Window, div, prelude::*, px};
use tentacle_client::CardModel;

use crate::cards::markers::{format_community_rating, star_ink};
use crate::components::{Tone, tag, title};
use crate::ribbon::{Ribbon, RibbonSource};
use crate::theme::{self, ThemeMode, TitleSize};
use crate::{Icon, i18n, icon};

/// Les marges du volet (`.flap`).
pub const PAD: f32 = 18.0;
const TITLE: f32 = 27.0;
const LINE: f32 = 19.5;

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

/// Le volet, dans `width` × `height`.
pub fn flap(card: &CardModel, (width, height): (f32, f32), parts: FlapParts, window: &Window) -> Div {
    let p = theme::palette();
    let room = width - PAD * 2.0;
    let title_lines = if one_line(&parts.name, room - 2.0, window) {
        1
    } else {
        2
    };
    let overview = card
        .item
        .overview
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    let extras = parts.stars.is_some() || !parts.chips.is_empty();
    let lines = overview_lines(height, title_lines, extras);
    let picture = card.poster_url.as_deref().or(card.banner_url.as_deref());
    let started = card.progress_percent >= 1.0 && card.progress_percent < 100.0;
    let ribbon = Ribbon::new(RibbonSource::new(&card.item.id, picture));
    let ribbon = if started {
        ribbon.progress((card.progress_percent / 100.0) as f32)
    } else {
        ribbon
    };
    div()
        .w(px(width))
        .h(px(height))
        .p(px(PAD))
        .pb(px(16.0))
        .flex()
        .flex_col()
        .child(
            title(parts.name, TitleSize::D3)
                .max_width(px(room))
                .lines(title_lines)
                .color(p.text_primary),
        )
        .child(
            div()
                .mt(px(5.0))
                .flex()
                .flex_none()
                .gap(px(8.0))
                .text_size(px(13.0))
                .line_height(px(18.0))
                .text_color(p.text_tertiary)
                .child(div().min_w_0().truncate().child(facts(card)))
                .children(note(card).map(|note| {
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(4.0))
                        .child(icon(Icon::StarFill, px(12.0), star_ink()))
                        .child(note)
                })),
        )
        .children(extras.then(|| {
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
        }))
        .children(overview.filter(|_| lines > 0).map(|text| {
            div()
                .my(px(9.0))
                .flex_none()
                .text_size(px(13.5))
                .line_height(px(LINE))
                .text_color(p.text_secondary)
                .line_clamp(lines)
                .text_ellipsis()
                .child(text)
        }))
        .child(div().flex_none().w_full().mt(px(3.0)).child(ribbon))
        .child(div().mt_auto().child(parts.gestures))
}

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
