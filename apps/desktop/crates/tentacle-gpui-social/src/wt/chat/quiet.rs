//! LE FIL VIDE : ceux qui sont là, ce qu'on peut faire, et trois mots qui partent d'un clic.
use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder,
    px,
};
use tentacle_client::WatchTogetherIntent;
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::super::rows::portrait;
use super::super::seat_view;
use super::{Chat, Skin};

/// Les visages montrés ; au-delà, le fil le dira.
const FACES: usize = 4;
const FACE: f32 = 40.0;

impl Chat {
    pub(super) fn quiet(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let view = seat_view(cx);
        let people = view
            .iter()
            .flat_map(|view| view.member_rows.iter().zip(&view.member_faces));
        let others: Vec<_> = people.filter(|(row, _)| !row.is_self).take(FACES).collect();
        let alone = others.is_empty();
        let faces = others.into_iter().enumerate().map(|(rank, (_, face))| {
            div()
                .when(rank > 0, |face| face.ml(px(-10.0)))
                .rounded(theme::RADIUS_PILL)
                .child(portrait(face, FACE, None))
        });
        let head = div()
            .h(px(FACE))
            .flex()
            .items_center()
            .justify_center()
            .children(faces)
            .when(alone, |head| head.child(icon(Icon::ChatCircleText, px(30.0), skin.fg3)));
        let words = ["chatHello", "chatPopcorn", "chatReady"].map(|key| {
            let text = t!(&format!("watchTogether:{key}"));
            let (fill, sent) = (skin.fill_hover, text.clone());
            div()
                .id(key)
                .children(bench::probe(format!("wt-chat-word.{key}")))
                .h(px(34.0))
                .px(px(14.0))
                .flex()
                .items_center()
                .rounded(theme::RADIUS_PILL)
                .bg(skin.fill)
                .text_size(px(14.0))
                .text_color(skin.fg)
                .cursor_pointer()
                .hover(move |style| style.bg(fill))
                .active(|style| style.opacity(0.75))
                .child(text)
                .on_click(cx.listener(move |chat, _, _, cx| {
                    chat.send(WatchTogetherIntent::ChatSend { text: sent.clone() }, cx);
                }))
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .child(head)
            .child(
                div()
                    .mt(px(12.0))
                    .text_size(px(16.0))
                    .line_height(px(22.0))
                    .font_weight(theme::WEIGHT_650)
                    .text_color(skin.fg)
                    .child(t!("watchTogether:chatQuiet")),
            )
            .child(
                div()
                    .mt(px(3.0))
                    .max_w(px(300.0))
                    .text_size(px(13.5))
                    .line_height(px(19.0))
                    .text_color(skin.fg3)
                    .child(if alone {
                        t!("watchTogether:chatQuietAlone")
                    } else {
                        t!("watchTogether:chatQuietHint")
                    }),
            )
            .child(
                div()
                    .mt(px(14.0))
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(8.0))
                    .children(words),
            )
    }
}
