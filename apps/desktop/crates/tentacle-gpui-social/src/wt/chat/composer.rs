//! LA SAISIE : les réactions d'un clic (données par le moteur), puis UN champ en pilule où tout tient — le brouillon,
//! le compte des caractères restants à 40 de la limite (500), le sélecteur (`picker.rs`), et l'envoi, qui ne paraît
//! que lorsqu'il y a de quoi partir.
use gpui::{
    Animation, AnimationExt, AppContext, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_client::{ChatView, WatchTogetherIntent};
use tentacle_gpui_kit::components::{Field, FieldLook, InputEvent, InputState};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::{Chat, Skin, hold};
use tentacle_gpui_kit::components::Titled as _;

impl Chat {
    /// Le brouillon, gardé d'une page à l'autre.
    pub(super) fn draft(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(draft) = &self.draft {
            return draft.clone();
        }
        let draft = cx.new(|cx| InputState::new(window, cx).placeholder(t!("watchTogether:chatPlaceholder")));
        cx.subscribe_in(
            &draft,
            window,
            |chat, state, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    hold::typed();
                    if !state.read(cx).value().trim().is_empty() {
                        chat.tell(WatchTogetherIntent::ChatTyping, cx);
                    }
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => chat.submit(window, cx),
                _ => {}
            },
        )
        .detach();
        self.draft = Some(draft.clone());
        draft
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.draft.clone() else {
            return;
        };
        let text = draft.read(cx).value().trim().to_owned();
        if text.is_empty() {
            return;
        }
        draft.update(cx, |state, cx| state.set_value("", window, cx));
        self.send(WatchTogetherIntent::ChatSend { text }, cx);
    }

    /// Une réaction d'un clic : elle grossit sous la main, et part sans fermer quoi que ce soit.
    fn quick(&self, index: usize, emoji: &str, skin: &Skin, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (sent, fill) = (emoji.to_owned(), skin.fill_hover);
        div()
            .id(("wt-react", index))
            .relative()
            .children(tentacle_gpui_kit::bench::probe(format!("wt-react.{index}")))
            .size(px(34.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .text_size(px(19.0))
            .cursor_pointer()
            .hover(move |style| style.bg(fill).text_size(px(22.0)))
            .active(|style| style.text_size(px(18.0)))
            .child(emoji.to_owned())
            .on_click(cx.listener(move |chat, _, _, cx| {
                chat.send(WatchTogetherIntent::ChatReaction { emoji: sent.clone() }, cx)
            }))
    }

    /// Au bout du champ : ce qui reste de caractères, le sélecteur, l'envoi dès qu'il y a de quoi partir.
    fn ends(&self, typed: bool, remaining: i64, skin: &Skin, cx: &mut Context<Self>) -> Div {
        // `WT_CHAT_MAX_LENGTH` (500) ; le compte paraît à 40 de la limite (`COUNT_FROM`).
        let count = (remaining <= 40).then(|| {
            div()
                .text_size(px(11.5))
                .font_weight(theme::WEIGHT_650)
                .text_color(if remaining <= 0 { skin.accent } else { skin.fg3 })
                .child(remaining.to_string())
        });
        let send = typed.then(|| {
            div()
                .id("wt-chat-send")
                .title(t!("watchTogether:chatSend"))
                .children(tentacle_gpui_kit::bench::probe("wt-chat-send"))
                .size(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(skin.mine_fill())
                .cursor_pointer()
                .active(|style| style.opacity(0.8))
                .child(icon(Icon::PaperPlaneRightFill, px(15.0), skin.mine_ink()))
                .on_click(cx.listener(|chat, _, window, cx| chat.submit(window, cx)))
                .with_animation(
                    "wt-chat-send-in",
                    Animation::new(theme::DURATION_INSTANT).with_easing(theme::ease_out()),
                    |send, t| send.opacity(t),
                )
        });
        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .children(count)
            .child(self.picker_button(skin, cx))
            .children(send)
    }

    pub(super) fn composer(
        &self,
        view: &ChatView,
        skin: &Skin,
        draft: &Entity<InputState>,
        cx: &mut Context<Self>,
    ) -> Div {
        let quick = view.quick_reactions.iter().enumerate();
        let quick: Vec<_> = quick
            .map(|(index, emoji)| self.quick(index, emoji, skin, cx).into_any_element())
            .collect();
        let text = draft.read(cx).value();
        let typed = !text.trim().is_empty();
        let remaining = 500_i64 - text.chars().count() as i64;
        let field = Field::new(draft)
            .pill()
            .look(FieldLook {
                fill: skin.fill,
                edge: gpui::Rgba { a: 0.0, ..skin.fill },
                accent: skin.accent,
                ink: skin.fg,
            })
            .suffix(self.ends(typed, remaining, skin, cx));
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .h(px(34.0))
                    .mx(px(-4.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .children(quick),
            )
            .child(field)
    }
}
