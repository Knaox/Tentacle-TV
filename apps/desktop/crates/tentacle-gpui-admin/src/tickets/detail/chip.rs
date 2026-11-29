//! La pastille de statut d'un ticket.
use super::*;

/// La pastille de statut (`STATUS_STYLE[…].chip`).
pub(super) fn status_chip(status: &str, label: &str) -> Div {
    let p = theme::palette();
    let (fill, ink) = match status {
        "open" => (p.status_success_bg, p.status_success_fg),
        "in_progress" => (p.status_info_bg, p.status_info_fg),
        "resolved" => (p.accent_soft, p.accent),
        _ => (p.fill_soft, p.text_tertiary),
    };
    div()
        .h(px(24.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .bg(fill)
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .child(i18n::tr(label))
}

/// Un message du fil : l'auteur (pastille « Admin »), l'heure, le texte ; l'administration sur `--surface-3`.
pub(super) fn message_card(message: &tentacle_client::TicketMessage) -> Div {
    let p = theme::palette();
    div()
        .rounded(theme::RADIUS_XL)
        .p(px(16.0))
        .bg(if message.is_admin { p.surface_3 } else { p.surface_2 })
        .child(
            div()
                .mb(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(12.0))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if message.is_admin { p.accent } else { p.text_secondary })
                        .child(message.username.clone()),
                )
                .when(message.is_admin, |line| {
                    line.child(
                        div()
                            .h(px(20.0))
                            .px(px(6.0))
                            .flex()
                            .items_center()
                            .rounded(theme::RADIUS_PILL)
                            .bg(p.accent_soft)
                            .text_size(px(10.0))
                            .text_color(p.accent)
                            .child(t!("tickets:adminBadge")),
                    )
                })
                .child(
                    div()
                        .text_color(p.text_tertiary)
                        .child(message.created_at.replace('T', " ").get(..16).unwrap_or("").to_owned()),
                ),
        )
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_primary)
                .child(message.body.clone()),
        )
}
