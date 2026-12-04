//! Panneau fermé : la BULLE (48, le point des non-lus, immobile). Toujours : les APERÇUS des messages
//! reçus (`MessageToastLayer`, au-dessus de la bulle ; le moteur n'en crée pas panneau ouvert) et les
//! RÉACTIONS en rafale (`ReactionLayer` : une bulle par membre et contenu, les siennes comprises, dont
//! le compte pulse à chaque réaction de plus).
use gpui::SharedString;
use gpui::{
    Animation, AnimationExt, AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Styled, div, prelude::FluentBuilder, px,
};
use tentacle_client::ChatView;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::{Chat, Skin};

/// L'écart entre deux voies de réactions (`LANE_PX`).
const LANE: f32 = 76.0;

pub(super) fn bubble(unread: u32, skin: &Skin, cx: &mut Context<Chat>) -> Div {
    let filled = unread > 0;
    div().child(
        div()
            .id("wt-chat-bubble")
            .relative()
            .size(px(48.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(skin.capsule)
            .shadow(skin.edge())
            .cursor_pointer()
            .children(tentacle_gpui_kit::bench::probe("wt-chat-bubble"))
            .child(icon(
                if filled {
                    Icon::ChatCircleTextFill
                } else {
                    Icon::ChatCircleText
                },
                px(20.0),
                skin.fg,
            ))
            .when(filled, |bubble| {
                bubble.child(
                    div()
                        .absolute()
                        .top(px(2.0))
                        .right(px(2.0))
                        .size(px(14.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(skin.capsule)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(div().size(px(10.0)).rounded(theme::RADIUS_PILL).bg(skin.accent)),
                )
            })
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|chat, event: &gpui::MouseDownEvent, _, cx| {
                    chat.grab(super::placement::GrabKind::Move, true, event, cx)
                }),
            )
            // Un relâcher dans la même image que l'appui (clic bref) : la surface de capture n'est pas
            // encore peinte, c'est la bulle qui le reçoit.
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|chat, _, window, cx| chat.release(window, cx)),
            ),
    )
}

/// Les aperçus et les réactions, posés dans le calque du chat.
pub(super) fn layers(view: &ChatView, skin: &Skin) -> Vec<AnyElement> {
    let mut layers = Vec::new();
    if !view.toasts.is_empty() {
        let mut toasts = div()
            .absolute()
            .bottom(px(224.0))
            .right(px(24.0))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(6.0));
        for message in &view.toasts {
            let admin = message.from.as_deref() == Some("admin");
            toasts = toasts.child(
                div()
                    .max_w(px(300.0))
                    .min_w_0()
                    .pt(px(6.0))
                    .px(px(12.0))
                    .pb(px(7.0))
                    .rounded(px(18.0))
                    .rounded_tl(px(6.0))
                    .bg(skin.capsule)
                    .shadow(skin.edge())
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.0))
                            .font_weight(FontWeight(650.0))
                            .text_color(skin.accent)
                            .child(if admin {
                                t!("watchTogether:chatAdmin")
                            } else {
                                message.username.clone()
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(18.9))
                            .text_color(skin.fg)
                            .line_clamp(2)
                            .child(message.text.clone()),
                    ),
            );
        }
        layers.push(toasts.into_any_element());
    }
    for burst in &view.bursts {
        let glyph = match (&burst.gif, burst.emoji.clone()) {
            (Some(gif), _) => gif_glyph(gif),
            (None, Some(emoji)) => emoji_glyph(emoji, burst.count, &burst.last_key),
            (None, None) => continue,
        };
        layers.push(
            div()
                .absolute()
                .children(tentacle_gpui_kit::bench::probe(format!("wt-chat-burst.{}", burst.id)))
                .bottom(px(96.0))
                .right(px(64.0 + burst.lane as f32 * LANE))
                .flex()
                .flex_col()
                .items_center()
                .child(glyph)
                .child(
                    div()
                        .mt(px(2.0))
                        .max_w(px(120.0))
                        .truncate()
                        .px(px(6.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(theme::hex_alpha(0x18181B, 1.0))
                        .text_size(px(10.0))
                        .line_height(px(16.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::hex_alpha(0xFFFFFF, 0.85))
                        .child(burst.username.clone()),
                )
                .into_any_element(),
        );
    }
    layers
}

/// Un GIF reçu (`h-24 w-auto max-w-[160px] rounded-card`) : 96 de haut, sa largeur d'après ses
/// proportions, 160 au plus.
fn gif_glyph(gif: &tentacle_client::WtGifRef) -> AnyElement {
    let ratio = match (gif.w, gif.h) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => (w / h) as f32,
        _ => 1.0,
    };
    let height = 96.0_f32;
    let width = (height * ratio).min(160.0);
    div()
        .w(px(width))
        .h(px(height))
        .child(
            ImageBox::new(SharedString::from(gif.url.clone()), Some(gif.url.clone()))
                .display_size(gpui::size(px(width), px(height)))
                .rounded(theme::RADIUS_LG)
                .placeholder(Placeholder::None),
        )
        .into_any_element()
}

/// Un emoji en rafale : son compte « ×n », et la pulsation qui rejoue à chaque réaction de plus.
fn emoji_glyph(emoji: String, count: f64, last_key: &str) -> AnyElement {
    let pulse = count > 1.0;
    let glyph = div()
        .relative()
        .text_size(px(30.0))
        .line_height(px(36.0))
        .child(emoji)
        .when(pulse, |glyph| {
            glyph.child(
                div()
                    .absolute()
                    .top(px(-4.0))
                    .right(px(-20.0))
                    .px(px(6.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::hex_alpha(0x18181B, 1.0))
                    .text_size(px(11.0))
                    .line_height(px(18.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::hex_alpha(0xFFFFFF, 1.0))
                    .child(format!("×{}", count)),
            )
        });
    // La pulsation : l'élément change de clé à chaque réaction de plus, l'animation rejoue
    // (`wtc-burst` : 1,22 → 1 en 220 ms ; GPUI n'ayant pas d'échelle, la taille du glyphe).
    glyph
        .with_animation(
            gpui::ElementId::Name(format!("wt-burst-{last_key}").into()),
            Animation::new(std::time::Duration::from_millis(220)).with_easing(theme::ease_out()),
            move |glyph, t| {
                let scale = if pulse { 1.22 - 0.22 * t } else { 1.0 };
                glyph.text_size(px(30.0 * scale))
            },
        )
        .into_any_element()
}
