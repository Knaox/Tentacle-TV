//! L'en-tête d'ADMINISTRATION d'une extension (contrat additif du 29/11 : `header.icon`, sans image
//! ni fond) : une CARTE, comme `AdminHeader` de CEF — panneau arrondi (3xl) au halo de marque, la
//! tuile 56 au dégradé de marque et son glyphe blanc (28), le titre 24, la phrase, les pastilles
//! d'état À DROITE.
use gpui::{Div, FontWeight, Stateful, div, linear_color_stop, linear_gradient, prelude::*, px};
use tentacle_client::ViewBadge;
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY};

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
        let mut halo = p.brand;
        halo.a = 0.22;
        let mut clear = p.brand;
        clear.a = 0.0;
        let tile = div()
            .size(px(56.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_2XL)
            .bg(linear_gradient(
                135.0,
                linear_color_stop(p.brand_dark, 0.0),
                linear_color_stop(p.brand, 1.0),
            ))
            .children(look::named_icon(Some(glyph), 28.0, p.on_media_primary));
        let mut words = div().min_w_0().flex_1().child(
            div()
                .font_family(FONT_DISPLAY)
                .text_size(px(24.0))
                .line_height(px(32.0))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_primary)
                .child(title.to_owned()),
        );
        if let Some(subtitle) = subtitle {
            words = words.child(
                div()
                    .mt(px(2.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(subtitle.to_owned()),
            );
        }
        div()
            .id(look::id(key, "header"))
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded(theme::RADIUS_3XL)
            .bg(p.fill_subtle)
            .border_1()
            .border_color(p.border_subtle)
            .p(px(24.0))
            // Le halo de marque, fixe (rien ne s'anime) : du coin haut gauche vers le panneau.
            .child(div().absolute().inset_0().bg(linear_gradient(
                150.0,
                linear_color_stop(halo, 0.0),
                linear_color_stop(clear, 0.6),
            )))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(16.0))
                    .child(tile)
                    .child(words)
                    .children(badges.iter().map(super::settings::chip)),
            )
    }
}
