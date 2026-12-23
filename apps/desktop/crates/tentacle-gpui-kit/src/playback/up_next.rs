//! La carte « À suivre » du lecteur (l'image, « À suivre », le titre, « Lire maintenant dans 7 s ») et la
//! jauge de ses décomptes : une fonction PURE du kit, que le lecteur rend sur la vidéo et que Réglages ›
//! Lecture montre en aperçu (REC-45) sans dépendre du lecteur. En graphite et en blanc dans les deux thèmes : elle se pose sur la vidéo.

use std::sync::Arc;

use gpui::{
    Corners, Div, FontFeatures, InteractiveElement, ParentElement, Pixels, SharedString, Stateful, Styled, div,
    linear_color_stop, linear_gradient, px, relative, size,
};

use crate::images::{ImageBox, Placeholder};
use crate::theme::{self, ShadowLayer, hex, hex_alpha};
use crate::{Icon, bench, components, icon, t};

/// Le blanc et l'encre des gestes posés sur la vidéo.
pub const IVORY: u32 = 0xFFFFFF;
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

/// La largeur de la carte.
const WIDTH: f32 = 380.0;
const RADIUS: Pixels = px(22.0);

/// La carte « À suivre » : l'image 16:8 fondue vers l'encre, le mot, la croix, le titre en lettres
/// étroites et le geste blanc, son décompte dedans. Aux coins et à l'encre des panneaux du lecteur.
pub fn up_next_card(card: UpNextCard, play: Stateful<Div>, close: Stateful<Div>) -> Div {
    let white = hex(0xFFFFFF);
    let picture = size(px(WIDTH), px(WIDTH / 2.0));
    let mut image = div().relative().w(picture.width).h(picture.height);
    if card.image.is_some() {
        image = image.child(
            ImageBox::new("player-upnext-image", card.image)
                .display_size(picture)
                .placeholder(Placeholder::None)
                // GPUI ne rogne pas l'image à l'arrondi de la carte : elle porte celui du haut.
                .corners(Corners {
                    top_left: RADIUS,
                    top_right: RADIUS,
                    ..Corners::default()
                })
                .eager(),
        );
    }
    let fade = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(relative(0.62))
        .bg(vertical(ground(0.0), ground(1.0)));
    let close = close
        .absolute()
        .right(px(10.0))
        .top(px(10.0))
        .size(px(40.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0x101012, 0.78))
        .hover(|style| style.bg(hex_alpha(0x29292B, 0.9)))
        .cursor_pointer()
        .child(icon(Icon::X, px(16.0), white))
        .children(bench::probe("player.upnext-dismiss"));
    let play = play
        .relative()
        .h(px(44.0))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(9.0))
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(white)
        .hover(|style| style.bg(hex(0xE4E4E8)))
        .cursor_pointer()
        .children(countdown_fill(card.elapsed))
        .child(icon(Icon::PlayFill, px(17.0), hex(INK)).relative())
        .child(
            div()
                .relative()
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(theme::WEIGHT_650)
                .font_features(tabular_nums())
                .text_color(hex(INK))
                .child(card.play_label),
        )
        .children(bench::probe("player.upnext-play"));
    let words = div()
        .px(px(20.0))
        .pb(px(20.0))
        .child(
            div()
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(hex_alpha(0xFFFFFF, 0.84))
                .child(SharedString::from(t!("player:upNext"))),
        )
        .child(
            div().mt(px(4.0)).child(
                components::title(card.title, components::TitleSize::D3)
                    .max_width(px(WIDTH - 40.0))
                    .lines(2)
                    .color(white),
            ),
        )
        .child(div().mt(px(16.0)).child(play));
    div()
        .w(px(WIDTH))
        .rounded(RADIUS)
        .bg(ground(1.0))
        .shadow(theme::box_shadow(&[ShadowLayer {
            x: 0.0,
            y: 30.0,
            blur: 60.0,
            spread: -20.0,
            color: hex_alpha(0x000000, 0.9),
            inset: false,
        }]))
        // Le pointeur s'arrête à la carte, la MOLETTE la traverse : posée dans une page (l'aperçu des
        // réglages), la page défile encore sous elle.
        .block_mouse_except_scroll()
        .child(image.child(fade).child(close))
        // Les mots montent sur le fondu de l'image.
        .child(words.mt(px(-22.0)).relative())
}

/// Le graphite de la carte : opaque, elle porte une image et des mots.
fn ground(alpha: f32) -> gpui::Rgba {
    hex_alpha(0x141416, alpha)
}

/// `linear-gradient(to bottom, haut, bas)`.
fn vertical(top: gpui::Rgba, bottom: gpui::Rgba) -> gpui::Background {
    linear_gradient(180.0, linear_color_stop(top, 0.0), linear_color_stop(bottom, 1.0))
}

/// `font-variant-numeric: tabular-nums` : le décompte ne danse pas.
fn tabular_nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
