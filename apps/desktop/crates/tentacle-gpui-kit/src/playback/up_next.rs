//! La carte « À suivre » du lecteur (`UpNextCard.tsx` — l'image 16:7, « À suivre », le titre, « Lire
//! maintenant dans 7 s ») et la jauge de ses décomptes : une fonction PURE du kit, que le lecteur rend
//! sur la vidéo et que Réglages › Lecture montre en aperçu (`NextEpisodePreview.tsx`, REC-45) sans
//! dépendre du lecteur. Habit sans verre : l'ivoire et l'encre, en dur dans les deux thèmes.

use std::sync::Arc;

use gpui::{
    Div, FontFeatures, InteractiveElement, ParentElement, SharedString, Stateful, StatefulInteractiveElement, Styled,
    div, linear_color_stop, linear_gradient, px, relative, size,
};

use crate::images::{ImageBox, Placeholder};
use crate::theme::{self, ShadowLayer, WEIGHT_BOLD, WEIGHT_SEMIBOLD, hex, hex_alpha};
use crate::{Icon, bench, components, icon, t};

/// `bg-[#F4F2EE]`, `text-[#131315]` : l'ivoire et l'encre des actions posées sur la vidéo.
pub const IVORY: u32 = 0xF4F2EE;
pub const INK: u32 = 0x131315;

/// La jauge d'un décompte : `bg-black/10`, de la gauche, à la fraction écoulée.
pub fn countdown_fill(elapsed: Option<f32>) -> Option<Div> {
    let elapsed = elapsed?.clamp(0.0, 1.0);
    Some(
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(relative(elapsed))
            // GPUI ne rogne pas un enfant à l'arrondi de son parent : la jauge porte le sien.
            .rounded_l(theme::RADIUS_PILL)
            .bg(hex_alpha(0x000000, 0.1)),
    )
}

pub struct UpNextCard {
    pub title: SharedString,
    pub image: Option<String>,
    /// « Lire maintenant dans 7 s », ou « Lire maintenant ».
    pub play_label: SharedString,
    /// La part écoulée du décompte.
    pub elapsed: Option<f32>,
}

/// La carte « À suivre » (420 px, rayon 20, encre de la page) : l'image 16:7 fondue vers la
/// carte, l'étiquette, la croix, le titre (Bricolage 16 / 600) et l'action ivoire.
pub fn up_next_card(card: UpNextCard, play: Stateful<Div>, close: Stateful<Div>) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let width = 420.0;
    let picture = size(px(width), px(width * 7.0 / 16.0));
    let mut image = div().relative().w(picture.width).h(picture.height).overflow_hidden();
    if card.image.is_some() {
        image = image.child(
            ImageBox::new("player-upnext-image", card.image)
                .display_size(picture)
                .placeholder(Placeholder::None)
                // GPUI ne rogne pas l'image à l'arrondi de la carte : elle porte le sien (son pied
                // se fond dans la carte).
                .rounded(px(20.0))
                .eager(),
        );
    }
    // `linear-gradient(rgba(0,0,0,0) 0%, rgba(15,15,21,.55) 55%, rgb(19,19,21) 100%)` : deux bandes.
    let fade = div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .h(relative(0.55))
                .bg(vertical(hex_alpha(0x000000, 0.0), hex_alpha(0x0F0F15, 0.55))),
        )
        .child(
            div()
                .w_full()
                .h(relative(0.45))
                .bg(vertical(hex_alpha(0x0F0F15, 0.55), hex(INK))),
        );
    let eyebrow = div()
        .absolute()
        .left(px(16.0))
        .top(px(12.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(10.0))
        .py(px(4.0))
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0x0B0B0C, 0.72))
        .text_size(px(11.0))
        .line_height(px(16.5))
        .font_weight(WEIGHT_BOLD)
        .text_color(hex(0xFFFFFF))
        .child(
            div()
                .flex_none()
                .size(px(6.0))
                .rounded(theme::RADIUS_PILL)
                .bg(hex_alpha(0xFFFFFF, 0.9)),
        )
        .child(SharedString::from(t!("player:upNext").to_uppercase()));
    let close = close
        .absolute()
        .right(px(8.0))
        .top(px(8.0))
        .size(px(44.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0x000000, 0.55))
        .cursor_pointer()
        .child(icon(Icon::X, px(16.0), hex_alpha(0xFFFFFF, 0.85)))
        .children(bench::probe("player.upnext-dismiss"))
        .tooltip(components::tip(t!("player:dismiss")));
    let play = play
        .relative()
        .mt(px(16.0))
        .min_h(px(44.0))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(hex(IVORY))
        .cursor_pointer()
        .children(countdown_fill(card.elapsed))
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_BOLD)
                .font_features(tabular_nums())
                .text_color(hex(INK))
                .child(icon(Icon::PlayFill, px(16.0), hex(INK)))
                .child(card.play_label),
        )
        .children(bench::probe("player.upnext-play"));
    div()
        .w(px(width))
        .overflow_hidden()
        .rounded(px(20.0))
        .bg(hex(INK))
        // `box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.35)`.
        .shadow(theme::box_shadow(&[ShadowLayer {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 1.0,
            color: hex_alpha(0x000000, 0.35),
            inset: false,
        }]))
        // Le pointeur s'arrête à la carte, la MOLETTE la traverse (le DOM de CEF la fait remonter) :
        // posée dans une page (l'aperçu des réglages), la page défile encore sous elle.
        .block_mouse_except_scroll()
        .child(image.child(fade).child(eyebrow).child(close))
        .child(
            div()
                .pt(px(4.0))
                .px(px(20.0))
                .pb(px(20.0))
                .child(
                    div()
                        .mt(px(2.0))
                        .font_family(theme::FONT_DISPLAY)
                        .text_size(px(16.0))
                        .line_height(px(22.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .line_clamp(2)
                        .child(card.title),
                )
                .child(play),
        )
}

/// `linear-gradient(to bottom, haut, bas)`.
fn vertical(top: gpui::Rgba, bottom: gpui::Rgba) -> gpui::Background {
    linear_gradient(180.0, linear_color_stop(top, 0.0), linear_color_stop(bottom, 1.0))
}

/// `font-variant-numeric: tabular-nums` : le décompte ne danse pas.
fn tabular_nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
