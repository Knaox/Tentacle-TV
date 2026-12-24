//! L'IMAGE d'un épisode du rayon, et tout ce qui se pose dessus : la part vue, « En cours », la coche d'un épisode vu,
//! le résumé quand on s'y arrête.

use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, div, prelude::*, px, relative, size};
use tentacle_client::PlaybackEpisodesRow;
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, icon, motion, t};

use super::episode_card::{Extra, number, numbered, overflows, part};
use super::scrim;
use super::shelf::Shelf;
use super::tokens::{fg, on_white, shade};

pub const RADIUS: f32 = 12.0;
/// Un épisode vu s'éteint d'autant.
const SEEN: f32 = 0.5;

/// La part vue, au pied de l'image.
fn line(part: f32) -> Div {
    let strip = |share: f32, alpha: f32| {
        div()
            .absolute()
            .left_0()
            .top_0()
            .bottom_0()
            .w(relative(share))
            .rounded(theme::RADIUS_PILL)
            .bg(hex_alpha(0xFFFFFF, alpha))
    };
    div()
        .absolute()
        .left(px(10.0))
        .right(px(10.0))
        .bottom(px(10.0))
        .h(px(3.0))
        .child(strip(1.0, 0.32))
        .child(strip(part.clamp(0.0, 1.0), 1.0))
}

/// L'image et tout ce qui se pose dessus.
pub fn picture(episode: &PlaybackEpisodesRow, extra: &Extra, shelf: Shelf, level: f32) -> Div {
    let shape = size(px(shelf.card), px(shelf.picture()));
    let radius = px(RADIUS);
    let layer = || div().absolute().inset_0().rounded(radius);
    let seen = episode.watched && !episode.playing;
    let progress = part(episode, extra.live);
    let url = extra.picture.clone().or_else(|| episode.image_url.clone());
    let title = numbered(episode);
    let title = overflows(&title, shelf).then(|| SharedString::from(title));
    let told = extra.told > 0.01;
    // Le résumé prend toute l'image : ce qui s'y posait s'efface à mesure.
    let marks = 1.0 - extra.told;
    div()
        .relative()
        .flex_none()
        .w(shape.width)
        .h(shape.height)
        .rounded(radius)
        .bg(hex(0x1F1F22))
        .children(url.map(|url| {
            ImageBox::new(image_id(format!("player-episode-{}", episode.item_id)), Some(url))
                .display_size(shape)
                .placeholder(Placeholder::None)
                .rounded(radius)
        }))
        .when(episode.image_url.is_none(), |picture| {
            let name = number(&episode.code).map(|number| number.to_string());
            picture.child(
                layer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(40.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(hex_alpha(0xFFFFFF, 0.24))
                    .children(name),
            )
        })
        .when(seen, |picture| {
            picture.child(layer().bg(shade(motion::mix(SEEN, 0.12, level))))
        })
        .when(progress.is_some(), |picture| {
            picture.child(
                layer()
                    .top(shape.height * 0.6)
                    .opacity(marks)
                    .bg(scrim::vertical(shade(0.0), shade(0.6))),
            )
        })
        .children(progress.map(|part| line(part).opacity(marks)))
        .when(episode.playing, |picture| {
            picture.child(tag(t!("player:panels.nowPlaying")).opacity(marks))
        })
        .when(seen, |picture| picture.child(check().opacity(marks)))
        .when(told, |picture| {
            picture.child(summary(title, extra.summary.clone(), shelf, extra.told))
        })
        .child(
            layer()
                .border_1()
                .border_color(hex_alpha(0xFFFFFF, motion::mix(0.12, 0.42, level))),
        )
}

/// « En cours ».
fn tag(label: impl Into<SharedString>) -> Div {
    div()
        .absolute()
        .top(px(10.0))
        .left(px(10.0))
        .h(px(24.0))
        .pl(px(8.0))
        .pr(px(10.0))
        .flex()
        .items_center()
        .gap(px(5.0))
        .rounded(theme::RADIUS_PILL)
        .bg(fg())
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_650)
        .text_color(on_white())
        .child(icon(Icon::PlayFill, px(11.0), on_white()))
        .child(label.into())
}

fn check() -> Div {
    div()
        .absolute()
        .top(px(10.0))
        .right(px(10.0))
        .size(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0x101012, 0.7))
        .child(icon(Icon::CheckBold, px(13.0), fg()))
}

/// Le résumé, sur l'image éteinte : autant de lignes qu'elle en tient. Le titre d'abord, quand sa ligne le coupe.
fn summary(title: Option<SharedString>, text: Option<SharedString>, shelf: Shelf, told: f32) -> Div {
    const LINE: f32 = 18.0;
    const PAD: f32 = 12.0;
    let lines = ((shelf.picture() - 2.0 * PAD) / LINE).floor().max(1.0) as usize;
    // Trois lignes au plus pour le titre ; il en laisse au résumé.
    let heading = title.as_ref().map_or(0, |title| {
        let signs = ((shelf.card - 2.0 * PAD) / 7.0).max(1.0);
        ((title.chars().count() as f32 / signs).ceil() as usize).clamp(1, 3)
    });
    let line = |lines: usize, weight: FontWeight| {
        div()
            .text_size(px(13.0))
            .line_height(px(LINE))
            .font_weight(weight)
            .text_color(fg())
            .line_clamp(lines)
            .text_ellipsis()
    };
    let left = lines.saturating_sub(heading);
    div()
        .absolute()
        .inset_0()
        .rounded(px(RADIUS))
        .p(px(PAD))
        .overflow_hidden()
        .opacity(told)
        .bg(shade(0.84))
        .children(title.map(|title| line(heading, WEIGHT_650).child(title)))
        .children(
            text.filter(|_| left > 0)
                .map(|text| line(left, FontWeight::MEDIUM).child(text)),
        )
}
