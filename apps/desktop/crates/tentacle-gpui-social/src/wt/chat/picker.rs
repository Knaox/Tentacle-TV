//! Le SÉLECTEUR (`ReactionPicker.tsx`, `EmojiTab.tsx`, `chatPicker.css`) : une feuille posée sur le
//! bas du fil, dans le panneau (248 de haut au plus) — les onglets « Emojis » et « GIF » (`gif_tab.rs`),
//! puis, pour les emojis, les huit catégories (un saut par signe) et la grille défilante (cases de
//! 34, emoji de 20). Un clic ENVOIE la réaction et ne ferme JAMAIS le sélecteur (la rafale est
//! voulue) ; il se ferme par la croix, Échap, un second clic sur son bouton ou la fermeture du
//! panneau. Écart : pas d'entrée animée (montée de 12).
use gpui::{
    Context, Div, InteractiveElement, ParentElement, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use tentacle_client::WatchTogetherIntent;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::emoji_data::EMOJI_CATEGORIES;
use super::{Chat, Skin};
use tentacle_gpui_kit::components::Titled as _;

impl Chat {
    /// Le bouton « Plus d'emojis » de la rangée des réactions (allumé quand le sélecteur est ouvert).
    pub(super) fn picker_button(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let open = self.picker_open;
        let fill = skin.fill_hover;
        div().child(
            div()
                .id("wt-chat-picker-open")
                .title(t!("watchTogether:pickerOpenEmojis"))
                .size(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .cursor_pointer()
                .hover(move |style| style.bg(fill))
                .when(open, |button| button.bg(skin.fill_hover))
                .child(icon(Icon::Smiley, px(20.0), if open { skin.fg } else { skin.fg2 }))
                .on_click(cx.listener(|chat, _, _, cx| {
                    chat.picker_open = !chat.picker_open;
                    cx.notify();
                })),
        )
    }

    /// Un onglet de la tête (`wtc-tab`) : choisi, sur l'aplat allumé.
    fn picker_tab(&self, gifs: bool, label: String, skin: &Skin, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let chosen = self.picker_gifs == gifs;
        let fill = skin.fill_hover;
        let fg = skin.fg;
        div()
            .id(if gifs {
                "wt-picker-tab-gif"
            } else {
                "wt-picker-tab-emoji"
            })
            .px(px(12.0))
            .py(px(5.0))
            .rounded(theme::RADIUS_PILL)
            .text_size(px(12.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(if chosen { skin.fg } else { skin.fg2 })
            .cursor_pointer()
            .when(chosen, |tab| tab.bg(skin.fill))
            .hover(move |style| style.bg(fill).text_color(fg))
            .child(label)
            .on_click(cx.listener(move |chat, _, _, cx| {
                chat.picker_gifs = gifs;
                cx.notify();
            }))
    }

    /// La feuille, posée sur le bas du fil ; `None` fermée.
    pub(super) fn picker(&mut self, skin: &Skin, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        if !self.picker_open {
            return None;
        }
        let fill = skin.fill_hover;
        let mut cats = div().flex().gap(px(2.0)).px(px(8.0)).pb(px(4.0));
        let mut sections = Vec::new();
        for (index, category) in EMOJI_CATEGORIES.iter().enumerate() {
            let scroll = self.picker_scroll.clone();
            cats = cats.child(
                div()
                    .id(SharedString::from(format!("wt-picker-cat-{}", category.id)))
                    .title(t!(&format!("watchTogether:{}", category.label_key)))
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(theme::RADIUS_MD)
                    .text_size(px(16.0))
                    .cursor_pointer()
                    .hover(move |style| style.bg(fill))
                    .child(category.icon)
                    .on_click(move |_, _, _| scroll.scroll_to_item(index)),
            );
            let mut cells = div().flex().flex_wrap();
            for (at, emoji) in category.emojis.split(' ').filter(|e| !e.is_empty()).enumerate() {
                let sent = emoji.to_owned();
                cells = cells.child(
                    div()
                        .id(SharedString::from(format!("wt-emoji-{}-{at}", category.id)))
                        .size(px(34.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_MD)
                        .text_size(px(20.0))
                        .cursor_pointer()
                        .hover(move |style| style.bg(fill))
                        .child(emoji.to_owned())
                        .on_click(cx.listener(move |chat, _, _, cx| {
                            chat.send(WatchTogetherIntent::ChatReaction { emoji: sent.clone() }, cx)
                        })),
                );
            }
            sections.push(
                div()
                    .px(px(8.0))
                    .child(
                        div()
                            .px(px(2.0))
                            .pt(px(8.0))
                            .pb(px(2.0))
                            .text_size(px(11.0))
                            .text_color(skin.fg3)
                            .child(t!(&format!("watchTogether:{}", category.label_key))),
                    )
                    .child(cells),
            );
        }
        let head = div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .px(px(8.0))
            .py(px(6.0))
            .child(self.picker_tab(false, t!("watchTogether:pickerTabEmojis"), skin, cx))
            .child(self.picker_tab(true, t!("watchTogether:pickerTabGifs"), skin, cx))
            .child(div().flex_1())
            .child(
                div()
                    .id("wt-picker-close")
                    .title(t!("watchTogether:pickerClose"))
                    .size(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .cursor_pointer()
                    .hover(move |style| style.bg(fill))
                    .child(icon(Icon::X, px(14.0), skin.fg2))
                    .on_click(cx.listener(|chat, _, _, cx| {
                        chat.picker_open = false;
                        cx.notify();
                    })),
            );
        let body = if self.picker_gifs {
            let width = self.room;
            vec![self.gif_tab(skin, width, window, cx)]
        } else {
            vec![
                cats,
                div().flex_1().min_h_0().flex().flex_col().child(
                    div()
                        .id("wt-picker-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.picker_scroll)
                        .pb(px(8.0))
                        .children(sections),
                ),
            ]
        };
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(256.0))
                .flex()
                .flex_col()
                .occlude()
                .rounded(px(16.0))
                .bg(gpui::Rgba { a: 1.0, ..skin.surface })
                .shadow(skin.edge())
                .child(head)
                .children(body),
        )
    }
}

/// La poignée de défilement du sélecteur (une par chat).
pub(super) fn new_scroll() -> ScrollHandle {
    ScrollHandle::new()
}
