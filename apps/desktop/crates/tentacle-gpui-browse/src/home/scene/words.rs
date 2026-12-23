//! LES MOTS de la scène : le titre géant, la ligne de faits, le résumé.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{AnyElement, App, Bounds, Div, ObjectFit, Pixels, SharedString, Size, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::cards::markers::star_ink;
use tentacle_gpui_kit::components::{Tone, tag, title};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, TitleSize, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::layout::{LINE, Layout};
use super::title::SceneTitle;

/// Le LOGO du film à la place de son titre écrit, quand il en a un. Coupé : la maquette écrit le titre, en
/// géant. Le seul endroit à changer pour le remettre dans la scène.
const LOGO: bool = false;
const LOGO_SIZE: (f32, f32) = (440.0, 128.0);

/// Du titre à la ligne de faits.
pub const FACTS_GAP: f32 = 16.0;
/// Le résumé tient en 52 caractères de large.
const OVERVIEW: f32 = 548.0;

/// Une note à une décimale, écrite comme la langue l'écrit (« 7,6 »).
fn rating(note: f64) -> String {
    let text = format!("{note:.1}");
    match tentacle_gpui_kit::i18n::current_lang() {
        tentacle_gpui_kit::i18n::Lang::Fr => text.replace('.', ","),
        tentacle_gpui_kit::i18n::Lang::En => text,
    }
}

/// La ligne de faits, du plus utile au moins utile : ce qui ne tient pas se coupe à droite.
fn facts(title: &SceneTitle) -> Div {
    let p = theme::palette();
    let mut line = div()
        .h(px(24.0))
        .flex()
        .items_center()
        .gap(px(14.0))
        .overflow_x_hidden()
        .whitespace_nowrap()
        .text_size(px(15.0))
        .line_height(px(24.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_secondary);
    let lead = title.episode_line().or_else(|| title.year.map(|year| year.to_string()));
    line = line.children(lead.map(|lead| div().child(lead)));
    if !title.genres.is_empty() {
        line = line.child(div().child(title.genres.join(", ")));
    }
    let quality = title.quality.iter().map(|quality| tag(quality.clone(), Tone::Neutral));
    line = line.children(quality);
    if let Some(left) = title.left() {
        line = line.child(
            div()
                .font_weight(WEIGHT_650)
                .text_color(p.accent)
                .child(t!("mue:scene.left", time = left)),
        );
    } else {
        line = line.children(title.runtime.clone().map(|runtime| div().child(runtime)));
    }
    line = line.children(title.community_rating.filter(|note| *note > 0.0).map(|note| {
        div()
            .flex()
            .items_center()
            .gap(px(5.0))
            .child(icon(Icon::StarFill, px(13.0), star_ink()))
            .child(rating(note))
    }));
    line.children(title.official_rating.clone().map(|rating| tag(rating, Tone::Neutral)))
        .children(title.languages.clone().map(|languages| tag(languages, Tone::Neutral)))
}

/// Le titre géant ; ou le logo du film (`LOGO`).
fn headline(scene: &SceneTitle, at: &Layout, width: Pixels) -> AnyElement {
    if let Some(url) = scene.logo.clone().filter(|_| LOGO) {
        let logo = ImageBox::new(SharedString::from(format!("scene-logo-{}", scene.id)), Some(url))
            .placeholder(Placeholder::None)
            .object_fit(ObjectFit::Contain)
            .object_left()
            .eager();
        return div()
            .w(px(LOGO_SIZE.0))
            .h(px(LOGO_SIZE.1))
            .child(logo)
            .into_any_element();
    }
    title(scene.name.clone(), TitleSize::D0)
        .max_width(width)
        .lines(at.title_lines)
        .color(theme::palette().text_primary)
        .into_any_element()
}

/// La place que prennent le titre, et les faits avec le résumé, relevée à la mise en place : l'ombre s'y cale.
#[derive(Clone, Copy, Default)]
pub struct Written {
    pub title: Size<Pixels>,
    pub reading: Size<Pixels>,
}

pub type Measure = Rc<Cell<Written>>;

/// Relève la taille du bloc où il est posé (`relative()`).
fn measure(measure: &Measure, keep: fn(&mut Written, Size<Pixels>)) -> impl IntoElement + use<> {
    let measure = measure.clone();
    let read = move |bounds: Bounds<Pixels>, _: &mut Window, _: &mut App| {
        let mut written = measure.get();
        keep(&mut written, bounds.size);
        measure.set(written);
    };
    canvas(read, |_, (), _, _| {}).absolute().inset_0().size_full()
}

/// Le titre, ses faits, son résumé, dans `width`.
pub fn words(scene: &SceneTitle, at: &Layout, width: Pixels, written: &Measure) -> Div {
    let overview = scene
        .card
        .item
        .overview
        .clone()
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty() && at.overview_lines > 0);
    let overview = overview.map(|text| {
        div()
            .mt(px(12.0))
            .max_w(px(OVERVIEW))
            .text_size(px(16.5))
            .line_height(px(LINE))
            .text_color(theme::palette().text_secondary)
            .line_clamp(at.overview_lines)
            .text_ellipsis()
            .child(text)
    });
    let title = div()
        .relative()
        .child(headline(scene, at, width))
        .child(measure(written, |written, size| written.title = size));
    let reading = div()
        .relative()
        .mt(px(FACTS_GAP))
        .child(facts(scene))
        .children(overview)
        .child(measure(written, |written, size| written.reading = size));
    div()
        .relative()
        .children(bench::probe("scene.words"))
        // Sa largeur est celle de ses mots, pas celle de la colonne.
        .child(div().flex().child(title))
        .child(reading)
}
