//! `StatsPeriodEmpty` : la tuile du calendrier, le titre, la phrase, « Voir depuis le début ».
use gpui::{AnyElement, Div, FontWeight, ParentElement, Styled, div, px};
use tentacle_gpui_kit::{Icon, icon, t, theme};

pub fn period_empty(show_all: AnyElement) -> Div {
    let p = theme::palette();
    // `py-16` ; le titre `mb-5` sous la tuile, la phrase `mt-2 leading-relaxed`, le bouton `mt-6`.
    div()
        .py(px(64.0))
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .size(px(64.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.accent_soft)
                .child(icon(Icon::CalendarBlank, px(26.0), p.accent)),
        )
        .child(
            div()
                .mt(px(20.0))
                .text_size(px(20.0))
                .line_height(px(28.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("stats:periodEmptyTitle")),
        )
        .child(
            div()
                .mt(px(8.0))
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_tertiary)
                .child(t!("stats:periodEmptyBody")),
        )
        .child(div().mt(px(24.0)).child(show_all))
}
