//! LE DESSIN d'un avis : une plaque, son signe dans un disque, son titre, ses lignes, ses gestes. Une phrase seule
//! tient en capsule ; une page garde ses couleurs, un film ne reçoit que du graphite et du blanc.
use gpui::{App, Div, Pixels, SharedString, Window, div, prelude::*, px};

use super::parts::{Inks, button, cross, inks, plate, quiet_link, sign};
use super::{Notice, Stage, Weight};
use crate::components::Button;
use crate::glass::GlassSurface;
use crate::icon;
use crate::theme::{self, WEIGHT_650};

/// La largeur d'une carte ; d'une affiche ; ce qu'une capsule prend au plus.
pub(super) const CARD: f32 = 420.0;
pub(super) const POSTER: f32 = 420.0;

/// Une confirmation : une phrase dans une capsule, et son geste.
fn capsule(notice: &Notice, stage: Stage, inks: &Inks) -> GlassSurface {
    let action = notice.primary.clone();
    plate(notice.key.clone(), 22.0, stage)
        .max_w(px(520.0))
        .min_h(px(44.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .pl(px(18.0))
        .pr(px(if action.is_some() { 5.0 } else { 18.0 }))
        .py(px(4.0))
        .children((notice.weight == Weight::Failed).then(|| icon(notice.glyph, px(18.0), inks.sign)))
        .child(
            div()
                .min_w_0()
                .py(px(6.0))
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_650)
                .text_color(inks.text)
                .child(notice.title.clone()),
        )
        .children(action.map(|(label, click)| button(&notice.key, "action", label, click, stage, false)))
}

/// Le titre d'un avis.
fn heading(notice: &Notice, inks: &Inks, size: f32) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(size + 5.0))
        .font_family(theme::FONT_DISPLAY)
        .font_weight(WEIGHT_650)
        .text_color(inks.text)
        .child(notice.title.clone())
}

fn main_button(notice: &Notice, stage: Stage) -> Option<Button> {
    let (label, click) = notice.primary.clone()?;
    Some(button(&notice.key, "primary", label, click, stage, true))
}

fn other_button(notice: &Notice, stage: Stage) -> Option<Button> {
    let (label, click) = notice.secondary.clone()?;
    Some(button(&notice.key, "secondary", label, click, stage, false))
}

/// La carte d'une page : le signe, ce qui se passe, ce qu'on peut faire. Sans ligne ni second geste, une rangée.
fn full(notice: &Notice, inks: &Inks) -> GlassSurface {
    let single = notice.lines.is_empty() && notice.secondary.is_none() && notice.link.is_none();
    let lines = notice.lines.iter().map(|line| {
        div()
            .mt(px(3.0))
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(inks.soft)
            .child(line.clone())
    });
    let main = main_button(notice, Stage::Page);
    let other = other_button(notice, Stage::Page);
    let (beside, below) = if single {
        (main, None)
    } else {
        let row = (main.is_some() || other.is_some()).then(|| {
            div()
                .mt(px(10.0))
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .children(main)
                .children(other)
        });
        (None, row)
    };
    let link = notice.link.clone().map(|(label, click)| {
        let id = SharedString::from(format!("notice.{}.link", notice.key));
        div()
            .mt(px(4.0))
            .flex()
            .child(quiet_link(id, label, move |window, cx| click(window, cx)))
    });
    let close = notice.close.clone().map(|click| cross(&notice.key, click, inks));
    plate(notice.key.clone(), if single { 27.0 } else { 22.0 }, Stage::Page)
        .w(px(CARD))
        .flex()
        .when(single, |card| card.items_center())
        .when(!single, |card| card.items_start())
        .gap(px(12.0))
        .p(px(if single { 8.0 } else { 12.0 }))
        .child(sign(notice, inks))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(heading(notice, inks, 16.0))
                .children(lines)
                .children(below)
                .children(link),
        )
        .children(beside)
        .children(close.map(|close| {
            div()
                .when(!single, |cross| cross.mt(px(-4.0)).mr(px(-4.0)))
                .child(close)
        }))
}

/// Sur un film : tout sur une rangée basse, dans le coin. Les gestes à côté des mots, jamais dessous.
fn row(notice: &Notice, inks: &Inks, room: Pixels) -> GlassSurface {
    let close = notice.close.clone().map(|click| cross(&notice.key, click, inks));
    plate(notice.key.clone(), 27.0, Stage::Film)
        .max_w(room)
        .flex()
        .items_center()
        .gap(px(12.0))
        .p(px(8.0))
        .when(close.is_none(), |row| row.pr(px(18.0)))
        .child(sign(notice, inks))
        .child(
            div()
                .min_w_0()
                .child(heading(notice, inks, 15.0))
                .children(notice.lines.iter().map(|line| {
                    div()
                        .text_size(px(13.5))
                        .line_height(px(18.0))
                        .text_color(inks.soft)
                        .child(line.clone())
                })),
        )
        .children(main_button(notice, Stage::Film))
        .children(other_button(notice, Stage::Film))
        .children(close)
}

/// L'avis, à cet endroit.
pub(super) fn draw(notice: &Notice, stage: Stage, window: &mut Window, cx: &mut App) -> GlassSurface {
    let inks = inks(notice.weight, stage);
    if let Some(poster) = &notice.poster {
        let body = poster(window, cx);
        let close = notice.close.clone().map(|click| cross(&notice.key, click, &inks));
        return plate(notice.key.clone(), 24.0, stage)
            .w(px(POSTER))
            .text_color(inks.text)
            .child(body)
            .children(close.map(|close| div().absolute().top(px(10.0)).right(px(10.0)).child(close)));
    }
    let brief = matches!(notice.weight, Weight::Brief | Weight::Failed) && notice.lines.is_empty();
    match stage {
        _ if brief => capsule(notice, stage, &inks),
        Stage::Page => full(notice, &inks),
        Stage::Film => row(notice, &inks, (window.viewport_size().width * 0.44).max(px(420.0))),
    }
}
