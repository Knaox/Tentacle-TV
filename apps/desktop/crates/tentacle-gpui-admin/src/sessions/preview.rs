//! L'APERÇU de la rédaction (`MessageBannerCard still` / `AdminChatNote`) : le bandeau tel que la
//! personne le verra — titre, message, durée d'affichage —, ou la note du chat d'un groupe ; pâli
//! tant que rien n'est écrit.
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_gpui_kit::{t, theme};

pub fn preview(
    header: &str,
    text: &str,
    to_chat: bool,
    duration: Option<u32>,
    durations: &[(Option<u32>, &str)],
) -> Div {
    let p = theme::palette();
    let empty = text.trim().is_empty();
    let header = header.to_owned();
    div()
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .border_1()
        .border_color(p.border_subtle)
        .p(px(14.0))
        .when(empty, |card| card.opacity(0.6))
        .when(!header.is_empty(), |card| {
            card.child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(header.clone()),
            )
        })
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(21.0))
                .text_color(p.text_secondary)
                .child(if empty {
                    t!("sessions:composerPreviewEmpty")
                } else {
                    text.trim().to_owned()
                }),
        )
        .when(!to_chat, |card| {
            let key = durations
                .iter()
                .find(|(value, _)| *value == duration)
                .map_or("sessions:durationUntilClosed", |(_, key)| key);
            card.child(
                div()
                    .mt(px(8.0))
                    .text_size(px(11.0))
                    .text_color(p.text_tertiary)
                    .child(t!(key)),
            )
        })
}
