//! L'en-tête d'ADMINISTRATION d'une extension (contrat additif du 29/11 : `header.icon`, sans image
//! ni fond) : l'en-tête d'une page d'administration de la refonte — la tuile de l'extension, son titre à
//! l'affiche, sa phrase, ses états à droite.
use gpui::{Div, Stateful, div, prelude::*, px};
use tentacle_client::ViewBadge;
use tentacle_gpui_kit::components::{self, TitleSize};
use tentacle_gpui_kit::theme;

use crate::look;
use crate::pane::Pane;

impl Pane {
    pub(super) fn admin_header(
        &self,
        key: &str,
        title: &str,
        subtitle: Option<&str>,
        glyph: &str,
        badges: &[ViewBadge],
    ) -> Stateful<Div> {
        let p = theme::palette();
        let tile = div()
            .size(px(58.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(16.0))
            .bg(p.accent_soft)
            .children(look::named_icon(Some(glyph), 28.0, p.accent));
        let words = div()
            .min_w(px(260.0))
            .flex_1()
            .child(
                components::title(title.to_owned(), TitleSize::D1)
                    .max_width(px(640.0))
                    .lines(2)
                    .color(p.text_primary),
            )
            .children(subtitle.map(|subtitle| {
                div()
                    .mt(px(10.0))
                    .max_w(px(640.0))
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .text_color(p.text_secondary)
                    .child(subtitle.to_owned())
            }));
        div()
            .id(look::id(key, "header"))
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(20.0))
            .child(tile)
            .child(words)
            .children(badges.iter().map(super::settings::chip))
    }
}
