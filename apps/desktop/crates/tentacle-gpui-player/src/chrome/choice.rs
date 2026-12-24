//! LE MENU DES PISTES ET DE LA QUALITÉ : trois onglets, et sous le nom de chacun ce qui est choisi — on sait où l'on en
//! est sans rien ouvrir. Puis les choix : ce que c'est, et en dessous ce que ça change, en mots de tous les jours.
//!
//! Même famille que le rayon des épisodes : la même encre, le même blanc pour ce qui est choisi.

use std::sync::Arc;

use gpui::{
    App, Div, ElementId, FontWeight, IntoElement, ParentElement, Pixels, Rgba, SharedString, Stateful, Styled, Window,
    div, prelude::*, px,
};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, motion};

use super::tokens::{HOVER, fg, fg_2, fg_3, tabular_nums, veil};

/// La largeur du menu.
pub const WIDTH: Pixels = px(404.0);
/// La marge autour des onglets et des choix.
const PAD: f32 = 10.0;
const TABS: f32 = 58.0;

/// Un onglet : son nom, et ce qui y est choisi.
pub struct Tab {
    pub id: &'static str,
    pub label: SharedString,
    pub value: SharedString,
}

/// La largeur d'un onglet parmi `count`.
fn tab_width(count: usize) -> f32 {
    (f32::from(WIDTH) - 2.0 * PAD) / count.max(1) as f32
}

/// La ligne des onglets ; `place` : le rang de celui qu'on montre — entre deux pendant qu'on passe de l'un à l'autre.
pub fn tabs(count: usize, place: f32, tabs: impl IntoIterator<Item = Stateful<Div>>) -> Div {
    let wide = tab_width(count);
    div()
        .relative()
        .flex_none()
        .m(px(PAD))
        .mb(px(4.0))
        .h(px(TABS))
        .flex()
        .when(count > 1, |row| {
            row.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(place * wide))
                    .w(px(wide))
                    .rounded(px(13.0))
                    .bg(hex_alpha(0xFFFFFF, 0.13)),
            )
        })
        .children(tabs)
}

pub fn tab(tab: Tab, count: usize, selected: bool, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id = ElementId::Name(format!("player-tab-{}", tab.id).into());
    let key = ElementId::NamedChild(Arc::new(id.clone()), "hover".into());
    let (level, track) = motion::hover(key, (HOVER, HOVER), theme::ease_css(), window, cx);
    let lit = if selected { 1.0 } else { level };
    div()
        .id(id)
        .relative()
        .w(px(tab_width(count)))
        .h_full()
        .px(px(12.0))
        .flex()
        .flex_col()
        .justify_center()
        .cursor_pointer()
        .on_hover(track)
        .children(bench::probe(format!("tab.{}", tab.id)))
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(17.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(motion::mix_rgba(fg_3(), fg_2(), lit))
                .child(tab.label),
        )
        .child(
            div()
                .truncate()
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_650)
                .text_color(motion::mix_rgba(fg_2(), fg(), lit))
                .child(tab.value),
        )
}

/// Le corps de l'onglet : il défile s'il dépasse.
pub fn body(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .min_h_0()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .px(px(PAD))
        .pb(px(PAD))
        .overflow_y_scroll()
}

/// Ce qui précise un choix, à droite ou sur sa ligne.
#[derive(Default)]
pub struct Words {
    pub title: SharedString,
    pub detail: Option<SharedString>,
    /// Les marques du fichier (« 4K », « HDR »).
    pub marks: Vec<&'static str>,
    /// Ce qui se compare d'un choix à l'autre.
    pub side: Option<SharedString>,
}

/// Un choix : la coche à gauche, son nom, ce qu'il change dessous.
pub fn choice(
    id: impl Into<ElementId>,
    active: bool,
    words: Words,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id: ElementId = id.into();
    let probe = bench::probe(format!("option.{id}"));
    let key = |scope: &'static str| ElementId::NamedChild(Arc::new(id.clone()), scope.into());
    let (level, track) = motion::hover(key("hover"), (HOVER, HOVER), theme::ease_css(), window, cx);
    let on = motion::transition(key("on"), active, HOVER, theme::ease_css(), window, cx);
    let ground = Rgba {
        a: motion::mix(motion::mix(0.0, 0.07, level), 0.1, on),
        ..veil()
    };
    let line = |size: f32, height: f32| div().text_size(px(size)).line_height(px(height));
    div()
        .id(id)
        .relative()
        .children(probe)
        .flex_none()
        .w_full()
        .min_h(px(46.0))
        .pl(px(12.0))
        .pr(px(14.0))
        .py(px(8.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .rounded(px(13.0))
        .bg(ground)
        .cursor_pointer()
        .on_hover(track)
        // La coche garde sa place : les noms restent alignés.
        .child(
            div()
                .flex_none()
                .w(px(18.0))
                .opacity(on)
                .child(icon(Icon::CheckBold, px(18.0), fg())),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            line(15.0, 21.0)
                                .min_w_0()
                                .truncate()
                                .font_weight(WEIGHT_SEMIBOLD)
                                .text_color(motion::mix_rgba(fg_2(), fg(), level.max(on)))
                                .child(words.title),
                        )
                        .children(words.marks.into_iter().map(super::panel::mark)),
                )
                .children(words.detail.map(|detail| {
                    line(13.0, 18.0)
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg_3())
                        .child(detail)
                })),
        )
        .children(words.side.map(|side| {
            line(13.0, 18.0)
                .flex_none()
                .font_features(tabular_nums())
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg_3())
                .child(side)
        }))
}

/// Ce qui se passe en ce moment : deux lignes, sans rien à choisir.
pub fn state(glyph: Icon, title: impl Into<SharedString>, detail: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .px(px(12.0))
        .pt(px(8.0))
        .pb(px(12.0))
        .flex()
        .gap(px(12.0))
        .child(
            div()
                .flex_none()
                .w(px(18.0))
                .pt(px(1.0))
                .child(icon(glyph, px(18.0), fg_2())),
        )
        .child(paragraph(title, detail))
}

/// Le titre d'un groupe de choix, et ce qu'ils ont en commun.
pub fn group(title: impl Into<SharedString>, detail: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .px(px(12.0))
        .pt(px(14.0))
        .pb(px(6.0))
        .child(paragraph(title, detail))
}

fn paragraph(title: impl Into<SharedString>, detail: impl Into<SharedString>) -> impl IntoElement {
    div()
        .min_w_0()
        .flex_1()
        .child(
            div()
                .text_size(px(15.0))
                .line_height(px(21.0))
                .font_weight(WEIGHT_650)
                .text_color(fg())
                .child(title.into()),
        )
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg_3())
                .child(detail.into()),
        )
}
