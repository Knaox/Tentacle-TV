//! CE QUI SE DIT DANS LE FIL : une bulle — la mienne à droite, dans mes couleurs —, un GIF, une ligne de réactions.
//! Le visage se tient au pied de ce qu'une personne dit d'affilée, son nom au-dessus. L'heure d'une bulle est à son
//! survol ; au milieu du fil, seulement quand la conversation a dormi.
use gpui::{
    AnyElement, App, Div, InteractiveElement, IntoElement, ObjectFit, ParentElement, Pixels, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, Window, div, img, prelude::FluentBuilder, px, size,
};
use tentacle_client::WtAvatarFace;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::images::{AnimatedStatus, ImageBox, Placeholder, animated};
use tentacle_gpui_kit::theme;

use super::super::rows::portrait;
use super::Skin;
use super::entries::Entry;
use super::moments::{Moment, What};
use super::words::clock;

pub(super) const FACE: f32 = 30.0;
const GUTTER: f32 = 10.0;
/// Les coins d'une bulle, et celui par où elle tient à la bulle voisine de la même suite.
const ROUND: f32 = 18.0;
const TIGHT: f32 = 6.0;
/// Un GIF dans le fil : le plus grand cadre qu'il prend.
const GIF_W: f32 = 220.0;
const GIF_H: f32 = 190.0;

/// L'heure, au milieu du fil.
pub(super) fn hour(at: f64, skin: &Skin) -> Div {
    div()
        .pt(px(14.0))
        .pb(px(2.0))
        .text_center()
        .text_size(px(11.5))
        .line_height(px(16.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .text_color(skin.fg3)
        .child(clock(at))
}

/// La marque des messages arrivés pendant l'absence.
pub(super) fn unread_mark(label: String, skin: &Skin) -> Div {
    let line = || div().flex_1().h(px(1.0)).bg(skin.accent).opacity(0.3);
    div()
        .mt(px(14.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_size(px(11.5))
        .line_height(px(16.0))
        .font_weight(theme::WEIGHT_650)
        .text_color(skin.accent)
        .child(line())
        .child(label)
        .child(line())
}

/// La place où une bulle peut s'étendre.
fn widest(room: Pixels) -> Pixels {
    (room - px(FACE + GUTTER)) * 0.84
}

/// Le texte d'un message, dans sa bulle ; des emojis seuls : en grand, sans bulle.
pub(super) fn bubble(text: &str, emoji_only: bool, entry: &Entry, id: &str, skin: &Skin) -> AnyElement {
    let shell = div()
        .id(SharedString::from(format!("wt-said-{id}")))
        .max_w_full()
        .tooltip(tip(clock(entry.at)));
    if emoji_only {
        return shell
            .px(px(2.0))
            .text_size(px(38.0))
            .line_height(px(46.0))
            .child(text.to_owned())
            .into_any_element();
    }
    let corner = |outer: bool| px(if outer { ROUND } else { TIGHT });
    let shell = shell
        .py(px(8.0))
        .px(px(14.0))
        .rounded(px(ROUND))
        .text_size(px(15.0))
        .line_height(px(21.0));
    if entry.is_self {
        shell
            .rounded_tr(corner(entry.first))
            .rounded_br(corner(entry.last))
            .bg(skin.mine_fill())
            .text_color(skin.mine_ink())
    } else {
        shell
            .rounded_tl(corner(entry.first))
            .rounded_bl(corner(entry.last))
            .bg(skin.bubble)
            .text_color(skin.fg)
    }
    .child(text.to_owned())
    .into_any_element()
}

/// Des réactions d'affilée : chaque emoji, et son compte s'il s'est répété.
pub(super) fn reactions(ranks: &[usize], moments: &[Moment], skin: &Skin) -> AnyElement {
    let mut line = div().flex().flex_wrap().items_center().gap(px(6.0)).py(px(2.0));
    for moment in ranks.iter().filter_map(|rank| moments.get(*rank)) {
        let What::Emoji(emoji) = &moment.what else { continue };
        line = line.child(
            div()
                .h(px(34.0))
                .flex()
                .items_center()
                .gap(px(5.0))
                .rounded(theme::RADIUS_PILL)
                .bg(skin.bubble)
                .px(px(10.0))
                .child(div().text_size(px(19.0)).line_height(px(24.0)).child(emoji.clone()))
                .when(moment.count > 1, |chip| {
                    chip.child(
                        div()
                            .text_size(px(12.5))
                            .line_height(px(18.0))
                            .font_weight(theme::WEIGHT_650)
                            .text_color(skin.fg2)
                            .child(format!("{}", moment.count)),
                    )
                }),
        );
    }
    line.into_any_element()
}

/// Le cadre d'un GIF : ses proportions, dans `GIF_W` × `GIF_H` et la place du fil. PUR.
fn gif_frame(dims: (Option<f64>, Option<f64>), room: f32) -> (f32, f32) {
    let ratio = match dims {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => (w / h) as f32,
        _ => 4.0 / 3.0,
    };
    let width = GIF_W.min(room).min(GIF_H * ratio).max(72.0);
    (width.round(), (width / ratio).clamp(48.0, GIF_H).round())
}

/// Un GIF : il joue à son arrivée et sous le pointeur (`plays`), sinon il se tient sur sa première image.
pub(super) fn gif(moment: &Moment, plays: bool, room: Pixels, skin: &Skin, window: &Window, cx: &mut App) -> Div {
    let What::Gif { url, w, h } = &moment.what else {
        return div();
    };
    let (width, height) = gif_frame((*w, *h), f32::from(widest(room)));
    let place = size(px(width), px(height));
    let still = || {
        ImageBox::new(
            SharedString::from(format!("wt-gif-still-{}", moment.key)),
            Some(url.clone()),
        )
        .display_size(place)
        .rounded(px(ROUND - 2.0))
        .placeholder(Placeholder::None)
        .into_any_element()
    };
    let shown = if plays {
        match animated(url, place, window, cx) {
            AnimatedStatus::Ready(image) => img(image)
                .id(SharedString::from(format!("wt-gif-plays-{}", moment.key)))
                .size_full()
                .object_fit(ObjectFit::Cover)
                .rounded(px(ROUND - 2.0))
                .into_any_element(),
            AnimatedStatus::Loading | AnimatedStatus::Failed => still(),
        }
    } else {
        still()
    };
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(ROUND - 2.0))
        .overflow_hidden()
        .bg(skin.bubble)
        .child(shown)
        .when(moment.count > 1, |frame| {
            frame.child(
                div()
                    .absolute()
                    .right(px(8.0))
                    .bottom(px(8.0))
                    .px(px(8.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::hex_alpha(0x18181B, 0.78))
                    .text_size(px(12.0))
                    .line_height(px(20.0))
                    .font_weight(theme::WEIGHT_650)
                    .text_color(theme::hex_alpha(0xFFFFFF, 1.0))
                    .child(format!("×{}", moment.count)),
            )
        })
}

/// Une ligne : le visage au pied de sa suite, le nom sur ce qui l'ouvre, puis ce qui se dit.
pub(super) fn line(entry: &Entry, face: WtAvatarFace, name: &str, body: AnyElement, room: Pixels, skin: &Skin) -> Div {
    let named = (entry.first && !entry.is_self).then(|| {
        div()
            .mb(px(4.0))
            .ml(px(14.0))
            .max_w_full()
            .truncate()
            .text_size(px(12.5))
            .line_height(px(16.0))
            .font_weight(theme::WEIGHT_650)
            .text_color(skin.fg2)
            .child(name.to_owned())
    });
    let said = div()
        .min_w_0()
        .max_w(widest(room))
        .flex()
        .flex_col()
        .when(entry.is_self, |said| said.items_end())
        .when(!entry.is_self, |said| said.items_start())
        .children(named)
        .child(body);
    div()
        .relative()
        .flex()
        .items_end()
        .gap(px(GUTTER))
        .mt(px(if entry.first { 12.0 } else { 3.0 }))
        .when(entry.is_self, |line| line.justify_end())
        .when(!entry.is_self, |line| {
            let slot = div().w(px(FACE)).flex_none();
            line.child(slot.when(entry.last, |slot| slot.child(portrait(&face, FACE, None))))
        })
        .child(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gif_keeps_its_shape_and_never_leaves_the_thread() {
        assert_eq!(gif_frame((Some(400.0), Some(300.0)), 300.0), (220.0, 165.0));
        // En hauteur : c'est la hauteur qui borne.
        assert_eq!(gif_frame((Some(300.0), Some(600.0)), 300.0), (95.0, 190.0));
        // Un fil étroit, des dimensions inconnues, un bandeau démesuré.
        assert_eq!(gif_frame((None, None), 180.0).0, 180.0);
        let banner = gif_frame((Some(2000.0), Some(100.0)), 300.0);
        assert!(banner.0 <= 220.0 && banner.1 >= 48.0, "{banner:?}");
    }
}
