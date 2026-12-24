//! LES MOTS de la scène : le titre géant, la ligne de faits, le résumé.
use gpui::{AnyElement, Bounds, Div, ObjectFit, Pixels, SharedString, Window, div, point, prelude::*, px, size};
use tentacle_gpui_kit::cards::markers::star_ink;
use tentacle_gpui_kit::components::{Tone, tag, title};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, TitleSize, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::glow::glow;
use super::layout::{LINE, Layout};
use super::title::SceneTitle;

/// Le LOGO du film à la place de son titre écrit, quand il en a un. Coupé : la maquette écrit le titre, en
/// géant. Le seul endroit à changer pour le remettre dans la scène.
const LOGO: bool = false;
const LOGO_SIZE: (f32, f32) = (440.0, 128.0);

/// La hauteur de la ligne de faits.
const FACTS: f32 = 24.0;
/// Le résumé tient en 52 caractères de large.
const OVERVIEW: f32 = 548.0;
const OVERVIEW_SIZE: f32 = 16.5;
const OVERVIEW_GAP: f32 = 12.0;

/// Une note à une décimale, écrite comme la langue l'écrit (« 7,6 »).
pub(crate) fn rating(note: f64) -> String {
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
        .h(px(FACTS))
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

/// Les lignes qui se lisent : les faits, et le résumé (trois au plus).
pub const LINES: usize = 4;
/// À peu près la largeur des faits.
const FACTS_WIDTH: f32 = 360.0;

fn overview(scene: &SceneTitle, at: &Layout) -> Option<String> {
    let text = scene.card.item.overview.as_deref()?.trim();
    (!text.is_empty() && at.overview_lines > 0).then(|| text.to_owned())
}

/// Où sont ces lignes dans la scène, de haut en bas ; `left` : où commencent les mots.
pub fn lines(scene: &SceneTitle, at: &Layout, left: Pixels, window: &Window) -> Vec<Bounds<Pixels>> {
    let long = overview(scene, at).map_or(0.0, |text| {
        let mut style = window.text_style();
        style.font_family = theme::FONT_TEXT.into();
        let run = style.to_run(text.len());
        // D'un seul tenant : une ligne de texte ne porte pas de retour.
        let text = SharedString::from(text.replace('\n', " "));
        f32::from(
            window
                .text_system()
                .shape_line(text, px(OVERVIEW_SIZE), &[run], None)
                .width,
        )
    });
    let count = ((long / OVERVIEW).ceil() as usize).min(at.overview_lines);
    let gap = if count == 0 { 0.0 } else { OVERVIEW_GAP };
    let top = at.buttons_top() - count as f32 * LINE - gap;
    let line = |y: f32, width: f32, height: f32| Bounds::new(point(left, px(y)), size(px(width), px(height)));
    let facts = line(top - FACTS, FACTS_WIDTH, FACTS);
    let rest = (0..count).map(|index| {
        let width = (long - OVERVIEW * index as f32).clamp(80.0, OVERVIEW);
        line(top + gap + LINE * index as f32, width, LINE)
    });
    std::iter::once(facts).chain(rest).collect()
}

/// Le titre, ses faits, son résumé, dans `width` ; `lines` et `glows` : ses lignes, et leur lueur.
pub fn words(scene: &SceneTitle, at: &Layout, width: Pixels, lines: &[Bounds<Pixels>], glows: &[f32]) -> Div {
    let p = theme::palette();
    let glow = |index: usize| glow(p.surface_0, glows.get(index).copied().unwrap_or(0.0));
    let behind = lines.iter().enumerate().skip(1).filter_map(|(index, line)| {
        let place = div().absolute().left_0().top(px(LINE * (index - 1) as f32));
        Some(place.w(line.size.width).h(px(LINE)).child(glow(index)?))
    });
    let overview = overview(scene, at).map(|text| {
        div()
            .relative()
            .mt(px(OVERVIEW_GAP))
            .max_w(px(OVERVIEW))
            .children(behind)
            .child(
                div()
                    .relative()
                    .text_size(px(OVERVIEW_SIZE))
                    .line_height(px(LINE))
                    .text_color(p.text_secondary)
                    .line_clamp(at.overview_lines)
                    .text_ellipsis()
                    .child(text),
            )
    });
    div()
        .relative()
        .children(bench::probe("scene.words"))
        .child(headline(scene, at, width))
        .child(
            div().mt(px(16.0)).flex().child(
                div()
                    .relative()
                    .min_w_0()
                    .children(glow(0))
                    .child(facts(scene).relative()),
            ),
        )
        .children(overview)
}
