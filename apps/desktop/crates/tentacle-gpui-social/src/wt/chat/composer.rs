//! Le bas du panneau (`ChatComposer`, `chatComposer.css`) : les réactions d'un clic
//! (`WT_QUICK_REACTIONS`, données par le moteur), puis le champ en pilule et l'envoi.
//! Puis « Plus d'emojis » (`picker.rs`) et, à 40 caractères de la limite (500), le compte des
//! caractères restants dans le champ (`wtc-count`, accentué à zéro).
use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder,
    px,
};
use tentacle_client::{ChatView, WatchTogetherIntent};
use tentacle_gpui_kit::components::{Field, FieldLook, InputState};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::{Chat, Skin};
use tentacle_gpui_kit::components::Titled as _;

impl Chat {
    pub(super) fn composer(
        &self,
        view: &ChatView,
        skin: &Skin,
        draft: &gpui::Entity<InputState>,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut reactions = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(2.0))
            .py(px(6.0))
            .px(px(8.0))
            .border_t_1()
            .border_color(skin.line);
        for (index, emoji) in view.quick_reactions.iter().enumerate() {
            let emoji = (*emoji).to_owned();
            let fill = skin.fill_hover;
            reactions = reactions.child(
                div()
                    .id(("wt-react", index))
                    .relative()
                    .children(tentacle_gpui_kit::bench::probe(format!("wt-react.{index}")))
                    .size(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(18.0))
                    .cursor_pointer()
                    .hover(move |style| style.bg(fill))
                    .child(emoji.clone())
                    .on_click(cx.listener(move |chat, _, _, cx| {
                        chat.send(WatchTogetherIntent::ChatReaction { emoji: emoji.clone() }, cx)
                    })),
            );
        }
        reactions = reactions
            .child(div().w(px(1.0)).h(px(20.0)).mx(px(4.0)).bg(skin.line))
            .child(self.picker_button(skin, cx));
        let typed = !draft.read(cx).value().trim().is_empty();
        // `WT_CHAT_MAX_LENGTH` (500) ; le compte paraît à 40 de la limite (`COUNT_FROM`).
        let remaining = 500_i64 - draft.read(cx).value().chars().count() as i64;
        let count = (remaining <= 40).then(|| {
            div()
                .absolute()
                .right(px(12.0))
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .text_size(px(11.0))
                .text_color(if remaining <= 0 { skin.accent } else { skin.fg3 })
                .child(remaining.to_string())
        });
        let send = div()
            .id("wt-chat-send")
            .title(t!("watchTogether:chatSend"))
            .size(px(40.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(if typed { skin.solid } else { skin.fill })
            .when(typed, |send| send.cursor_pointer())
            .child(icon(
                Icon::PaperPlaneRightFill,
                px(18.0),
                if typed { skin.solid_fg } else { skin.fg3 },
            ))
            .on_click(cx.listener(|chat, _, window, cx| chat.submit(window, cx)));
        div().flex_none().flex().flex_col().child(reactions).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .p(px(8.0))
                .border_t_1()
                .border_color(skin.line)
                .child(
                    div()
                        .relative()
                        .min_w_0()
                        .flex_1()
                        .child(Field::new(draft).pill().look(FieldLook {
                            fill: skin.fill,
                            edge: gpui::Rgba { a: 0.0, ..skin.fill },
                            accent: skin.accent,
                            ink: skin.fg,
                        }))
                        .children(count),
                )
                .child(send),
        )
    }
}
