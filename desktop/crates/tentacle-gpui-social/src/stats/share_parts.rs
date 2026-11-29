//! Les pièces du panneau « Partager mes statistiques » : ce qui devient public face à ce qui reste
//! privé (`StatsPrivacySummary.tsx`), et la ligne d'un résultat dite au plus près du geste.
use gpui::{ParentElement, Styled, div, px};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon};

const PUBLIC_KEYS: [&str; 6] = [
    "public_time",
    "public_profile",
    "public_tastes",
    "public_titles",
    "public_records",
    "public_loves",
];
const PRIVATE_KEYS: [&str; 5] = [
    "private_hours",
    "private_devices",
    "private_dates",
    "private_place",
    "private_list",
];

pub fn notice_line(notice: &Option<(bool, String)>) -> Option<gpui::Div> {
    let (ok, text) = notice.as_ref()?;
    let p = theme::palette();
    let ink = if *ok { p.status_success_fg } else { p.status_error_fg };
    Some(
        div()
            .flex()
            .items_start()
            .gap(px(6.0))
            .text_size(px(13.0))
            .text_color(ink)
            .child(icon(
                if *ok { Icon::CheckCircle } else { Icon::WarningCircle },
                px(15.0),
                ink,
            ))
            .child(text.clone()),
    )
}

pub fn privacy() -> gpui::Div {
    let p = theme::palette();
    let column = |title: &str, keys: &[&str], glyph: Icon, ink: gpui::Rgba| {
        div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .mb(px(8.0))
                    .text_size(px(12.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(i18n::tr(&format!("statsShare:{title}")).to_uppercase()),
            )
            .child(div().flex().flex_col().gap(px(6.0)).children(keys.iter().map(|key| {
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .text_color(p.text_secondary)
                    .child(icon(glyph, px(14.0), ink))
                    .child(i18n::tr(&format!("statsShare:{key}")))
            })))
    };
    div()
        .flex()
        .gap(px(20.0))
        .p(px(16.0))
        .rounded(theme::RADIUS_XL)
        .bg(p.fill_faint)
        .border_1()
        .border_color(p.border_subtle)
        .child(column("publicTitle", &PUBLIC_KEYS, Icon::CheckBold, p.brand_light))
        .child(column("privateTitle", &PRIVATE_KEYS, Icon::LockBold, p.text_tertiary))
}
