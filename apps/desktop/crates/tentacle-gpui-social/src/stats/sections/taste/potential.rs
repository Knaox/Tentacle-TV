//! « À voir » (`PotentialTile.tsx`) : les titres seulement gardés dans Ma liste, ni vus ni aimés —
//! un POTENTIEL, pas un avis ; le compte, quelques affiches (`StatsPage.potential_posters`), « Ma liste ».
use gpui::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use serde_json::Value;
use tentacle_client::StatsPage;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

/// « À voir » ; `None` : rien de gardé.
pub fn potential(stats: &StatsPage, raw: &Value) -> Option<Div> {
    let p = theme::palette();
    let count = raw["taste"]["potential"]["count"]
        .as_f64()
        .filter(|count| *count > 0.0)?;
    let posters = stats
        .potential_posters
        .iter()
        .flatten()
        .enumerate()
        .map(|(index, url)| {
            let tile = div()
                .w(px(36.0))
                .h(px(54.0))
                .rounded(theme::RADIUS_MD)
                .overflow_hidden()
                .bg(p.fill_soft)
                .border_2()
                .border_color(p.surface_1)
                .child(
                    ImageBox::new(
                        SharedString::from(format!("stats-potential-{index}")),
                        Some(url.clone()),
                    )
                    .display_size(gpui::size(px(36.0), px(54.0)))
                    .placeholder(Placeholder::None),
                );
            if index > 0 { tile.ml(px(-10.0)) } else { tile }
        });
    let text = div()
        .min_w_0()
        .child(
            div()
                .text_size(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("stats:potentialTitle")),
        )
        .child(
            div()
                .mt(px(2.0))
                .text_size(px(14.5))
                .text_color(p.text_secondary)
                .child(t!("stats:potentialBody", count = count)),
        )
        .child(
            div()
                .mt(px(2.0))
                .text_size(px(13.0))
                .text_color(p.text_tertiary)
                .child(t!("stats:potentialNote")),
        );
    let badge = div()
        .size(px(36.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_XL)
        .bg(p.fill_soft)
        .child(icon(Icon::BookmarkSimple, px(17.0), p.text_secondary));
    let cta = Button::new("stats-potential-cta", t!("stats:potentialCta"))
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .on_click(|_, _, cx: &mut App| route::navigate("/watchlist", cx));
    Some(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .mt(px(28.0))
            .rounded(px(18.0))
            .bg(p.surface_1)
            .px(px(22.0))
            .py(px(18.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .min_w_0()
                    .child(badge)
                    .child(text),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(16.0))
                    .child(div().flex().children(posters))
                    .child(cta),
            ),
    )
}
