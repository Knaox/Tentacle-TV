//! Les greffons de passages d'un réglage (`Plugins` de `SetupCheckDetails.tsx`) : lequel tourne,
//! lequel attend, et comment installer les autres (le dépôt à copier, l'officiel nommé).
use gpui::{
    App, ClipboardItem, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::model::Plugin;
use crate::kit::{self, Tone};

fn plugin_pill(state: &str) -> (Tone, &'static str) {
    match state {
        "active" => (Tone::Success, "pluginActive"),
        "restart" => (Tone::Warning, "pluginRestart"),
        "disabled" => (Tone::Neutral, "pluginDisabled"),
        _ => (Tone::Neutral, "pluginMissing"),
    }
}

/// Les greffons de passages : lequel tourne, lequel attend, et comment installer les autres.
pub(super) fn plugins(plugins: &[Plugin]) -> Div {
    let p = theme::palette();
    let mut grid = div().mt(px(4.0)).grid().grid_cols(2).gap(px(6.0));
    for (index, plugin) in plugins.iter().enumerate() {
        let (tone, key) = plugin_pill(&plugin.state);
        let homepage = plugin.homepage.clone();
        let repository = plugin
            .repository_url
            .clone()
            .filter(|_| !plugin.official && plugin.state == "missing");
        grid = grid.child(
            div()
                .min_w_0()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(8.0))
                .gap_y(px(4.0))
                .rounded(theme::RADIUS_MD)
                .bg(p.fill_subtle)
                .px(px(10.0))
                .py(px(6.0))
                .child(
                    div()
                        .id(("setup-plugin", index))
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_primary)
                        .when(homepage.is_some(), |link| {
                            link.cursor_pointer().hover(|style| style.opacity(0.8))
                        })
                        .child(plugin.name.clone())
                        .when_some(homepage, |link, url| {
                            link.child(icon(Icon::ArrowSquareOut, px(11.0), p.text_quaternary))
                                .on_click(move |_, _, cx: &mut App| cx.open_url(&url))
                        }),
                )
                .child(kit::pill(tone, t!(&format!("adminJellyfin:{key}")), true))
                .when(plugin.official && plugin.state == "missing", |cell| {
                    cell.child(
                        div()
                            .text_size(px(11.0))
                            .text_color(p.text_tertiary)
                            .child(t!("adminJellyfin:pluginOfficial")),
                    )
                })
                .when_some(repository, |cell, url| {
                    cell.child(
                        div()
                            .id(("setup-plugin-copy", index))
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .text_size(px(12.0))
                            .text_color(p.text_secondary)
                            .cursor_pointer()
                            .hover(|style| style.opacity(0.8))
                            .child(icon(Icon::Copy, px(14.0), p.text_secondary))
                            .child(t!("adminJellyfin:copyRepository"))
                            .on_click(move |_, _, cx: &mut App| {
                                cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
                                toast::show(cx, t!("adminJellyfin:repositoryCopied"));
                            }),
                    )
                }),
        );
    }
    grid
}
