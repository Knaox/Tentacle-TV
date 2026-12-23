//! UNE LIGNE du fil (`.bub`, `.bub.me2`) : l'avatar au pied de sa suite, le nom et l'heure sur le premier
//! message, la bulle — la mienne à droite, dans le dégradé —, les emojis seuls en grand.
use gpui::{Div, ParentElement, Pixels, Styled, div, prelude::FluentBuilder, px};
use tentacle_client::{WtAvatarFace, WtChatMessage};
use tentacle_gpui_kit::theme;

use super::super::rows::portrait;
use super::Skin;
use super::words::clock;

const FACE: f32 = 30.0;
/// Les coins d'une bulle, et celui par où elle tient à son auteur (ou à la bulle d'avant).
const ROUND: f32 = 16.0;
const TIGHT: f32 = 5.0;

/// Un message et sa place dans sa suite (les mots du moteur).
pub(super) struct Line<'a> {
    pub message: &'a WtChatMessage,
    pub is_self: bool,
    pub first: bool,
    pub last: bool,
    pub emoji_only: bool,
}

/// La marque des messages arrivés pendant l'absence.
pub(super) fn unread_mark(label: String, skin: &Skin) -> Div {
    let line = || div().flex_1().h(px(1.0)).bg(skin.accent).opacity(0.35);
    div()
        .mt(px(14.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_size(px(12.0))
        .font_weight(theme::WEIGHT_650)
        .text_color(skin.accent)
        .child(line())
        .child(label)
        .child(line())
}

pub(super) fn line(row: &Line, face: WtAvatarFace, room: Pixels, skin: &Skin) -> Div {
    let message = row.message;
    let top = px(if row.first { ROUND } else { TIGHT });
    let mut bubble = div()
        .max_w_full()
        .text_size(px(15.0))
        .line_height(px(22.0))
        .child(message.text.clone());
    bubble = if row.emoji_only {
        bubble
            .px(px(4.0))
            .text_size(px(34.0))
            .line_height(px(42.0))
            .text_color(skin.fg)
    } else {
        let bubble = bubble.py(px(8.0)).px(px(14.0)).rounded(px(ROUND));
        if row.is_self {
            bubble
                .rounded_tr(top)
                .rounded_br(px(TIGHT))
                .bg(skin.mine_fill())
                .text_color(skin.mine_ink())
        } else {
            bubble
                .rounded_tl(top)
                .rounded_bl(px(TIGHT))
                .bg(skin.bubble)
                .text_color(skin.fg)
        }
    };
    let meta = row.first.then(|| {
        div()
            .mb(px(4.0))
            .mx(px(4.0))
            .max_w_full()
            .flex()
            .gap(px(7.0))
            .text_size(px(12.0))
            .line_height(px(16.0))
            .text_color(skin.fg3)
            .when(!row.is_self, |meta| {
                let name = div()
                    .min_w_0()
                    .truncate()
                    .font_weight(theme::WEIGHT_650)
                    .text_color(skin.fg2);
                meta.child(name.child(message.username.clone()))
            })
            .child(div().flex_none().child(clock(message.at)))
    });
    let body = div()
        .min_w_0()
        .max_w((room - px(FACE + 10.0)) * 0.9)
        .flex()
        .flex_col()
        .when(row.is_self, |body| body.items_end())
        .when(!row.is_self, |body| body.items_start())
        .children(meta)
        .child(bubble);
    div()
        .relative()
        .flex()
        .items_end()
        .gap(px(10.0))
        .mt(px(if row.first { 10.0 } else { 3.0 }))
        .when(row.is_self, |line| line.justify_end())
        .when(!row.is_self, |line| {
            let slot = div().w(px(FACE)).flex_none();
            line.child(if row.last {
                slot.child(portrait(&face, FACE, None))
            } else {
                slot
            })
        })
        .child(body)
}
