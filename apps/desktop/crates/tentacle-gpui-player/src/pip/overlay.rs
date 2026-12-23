//! Ce qui se pose SUR la vidéo du PiP : deux voiles, les ronds à l'encre du lecteur, le titre et le temps — et
//! la progression, un trait BLANC au bas de l'image, seul élément visible au repos. Seule l'opacité s'anime
//! (200 ms) ; un bouton s'éclaire au survol (160 ms) et se resserre à la pression (97 %, 120 ms). Le dessin
//! seulement : la vue (`view.rs`) branche les gestes sur les éléments que rendent ces fonctions.

use gpui::{
    Div, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Stateful, Styled, div, linear_color_stop,
    linear_gradient, px, relative,
};
use tentacle_gpui_kit::theme::{self, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, motion};

use crate::chrome::buttons::skip_glyph;
use crate::chrome::format::format_duration;
use crate::chrome::tokens::{fg, fg_2, ink, ink_hover, shade, tabular_nums};

/// Le titre du film, dans l'image comme pendant l'attente.
pub(super) const TITLE: Pixels = px(17.0);

/// Les trois tailles de bouton de la référence : `h-8` (coins), `h-10` (sauts), `h-12` (lecture).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Chrome,
    Skip,
    Play,
}

impl Variant {
    fn size(self) -> f32 {
        match self {
            Variant::Chrome => 32.0,
            Variant::Skip => 40.0,
            Variant::Play => 48.0,
        }
    }
}

/// Ce que montre un bouton : son état de survol et de pression (0 → 1).
#[derive(Clone, Copy, Debug, Default)]
pub struct ButtonLook {
    pub hover: f32,
    pub press: f32,
}

/// Un bouton rond : la place garde sa taille, le disque s'y resserre à la pression (GPUI n'a pas
/// de `transform` : l'échelle 0,97 se rend par la taille). `glyph` reçoit la couleur du glyphe.
pub fn button(id: &'static str, variant: Variant, look: ButtonLook, glyph: impl IntoElement) -> Stateful<Div> {
    let size = variant.size();
    let disc = size * (1.0 - 0.03 * look.press.clamp(0.0, 1.0));
    div()
        .id(id)
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(
            div()
                .size(px(disc))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(motion::mix_rgba(ink(), ink_hover(), look.hover.clamp(0.0, 1.0)))
                .child(glyph),
        )
        .children(bench::probe(format!("pip.{id}")))
}

/// Un picto des coins (`h-4 w-4`).
pub fn corner_icon(which: Icon) -> impl IntoElement {
    icon(which, px(16.0), fg())
}

/// Lire / pause (`size={24}`), plein comme tout le transport.
pub fn play_icon(paused: bool) -> impl IntoElement {
    icon(if paused { Icon::PlayFill } else { Icon::PauseFill }, px(22.0), fg())
}

/// Reculer de 10, avancer de 30 : la flèche circulaire et son nombre.
pub fn skip_icon(back: bool) -> impl IntoElement {
    if back {
        skip_glyph(Icon::SeekBackGlyph, 10).into_any_element()
    } else {
        skip_glyph(Icon::SeekForwardGlyph, 30).into_any_element()
    }
}

/// Les deux dégradés : `h-16 from-black/60` en haut, `h-20 from-black/75` en bas (pas pendant
/// un chargement).
pub fn scrims(level: f32, loading: bool) -> impl IntoElement {
    let black = |a: f32| -> Hsla { shade(a).into() };
    div()
        .absolute()
        .inset_0()
        .opacity(level)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(64.0))
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(black(0.6), 0.0),
                    linear_color_stop(black(0.0), 1.0),
                )),
        )
        .when_some((!loading).then_some(()), |this, ()| {
            this.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(80.0))
                    .bg(linear_gradient(
                        0.0,
                        linear_color_stop(black(0.75), 0.0),
                        linear_color_stop(black(0.0), 1.0),
                    )),
            )
        })
}

/// Le titre, en lettres étroites, et le temps, au bas de l'image. La police se pose ICI : la fenêtre PiP
/// (et la carte de X11) n'hérite pas de celle de la fenêtre de l'application.
pub fn caption(title: &str, position: f64, duration: f64) -> impl IntoElement {
    let time = (duration > 0.0).then(|| {
        div()
            .flex_none()
            .text_color(fg_2())
            .font_features(tabular_nums())
            .child(format!("{} / {}", format_duration(position), format_duration(duration)))
    });
    div()
        .absolute()
        .left(px(12.0))
        .right(px(12.0))
        .bottom(px(10.0))
        .flex()
        .items_end()
        .gap(px(8.0))
        .font_family(theme::FONT_TEXT)
        .text_size(px(12.5))
        .line_height(px(17.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(theme::title_family(TITLE))
                .font_weight(theme::WEIGHT_BOLD)
                .text_size(TITLE)
                .line_height(px(20.0))
                .text_color(fg())
                .child(theme::title_text(title.to_owned())),
        )
        .children(time)
}

/// La progression au bas de l'image (3 points) : le rail s'efface avec le reste, la part lue reste.
pub fn progress(level: f32, fraction: f32) -> impl IntoElement {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(3.0))
        .child(div().absolute().inset_0().bg(hex_alpha(0xFFFFFF, 0.3)).opacity(level))
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w(relative(fraction.clamp(0.0, 1.0)))
                .bg(hex_alpha(0xFFFFFF, 0.92)),
        )
}

/// Un rang de boutons espacés (`gap-1.5` en haut à droite, `gap-4` au centre).
pub fn row(gap: Pixels) -> Div {
    div().flex().items_center().gap(gap)
}

use gpui::prelude::FluentBuilder as _;
