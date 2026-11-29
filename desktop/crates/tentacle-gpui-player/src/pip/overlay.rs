//! Ce qui se pose SUR la vidéo du PiP (`PipOverlay.tsx`) : deux dégradés noirs, les boutons à
//! l'encre, le titre et le temps — et la progression, un trait au bas de l'image, seul élément
//! visible au repos. Seule l'opacité s'anime (200 ms) ; un bouton s'éclaire au survol (160 ms) et
//! se resserre à la pression (97 %, 120 ms). Le dessin seulement : la vue (`view.rs`) branche les
//! gestes sur les éléments que rendent ces fonctions.

use gpui::{
    Div, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Rgba, Stateful, Styled, div, linear_color_stop,
    linear_gradient, px, relative,
};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon};

use crate::chrome::buttons::skip_glyph;
use crate::chrome::format::format_duration;
use crate::chrome::tokens::{progress_fill, tabular_nums};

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

/// Ce que montre un bouton : son état de survol et de pression (0 → 1), et le verre natif
/// (`plain` : la lecture garde l'encre, pas le disque ivoire).
#[derive(Clone, Copy, Debug)]
pub struct ButtonLook {
    pub hover: f32,
    pub press: f32,
    pub plain: bool,
}

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// `bg-[rgba(24,24,27,0.74)] hover:bg-[#18181B]` ; lecture : `bg-[#F4F2EE] hover:bg-white`.
fn colors(variant: Variant, look: ButtonLook) -> (Rgba, Rgba) {
    if variant == Variant::Play && !look.plain {
        (mix(hex(0xF4F2EE), hex(0xFFFFFF), look.hover), hex(0x131315))
    } else {
        (mix(hex_alpha(0x18181B, 0.74), hex(0x18181B), look.hover), hex(0xFFFFFF))
    }
}

/// Un bouton rond : la place garde sa taille, le disque s'y resserre à la pression (GPUI n'a pas
/// de `transform` : l'échelle 0,97 se rend par la taille). `glyph` reçoit la couleur du glyphe.
pub fn button(id: &'static str, variant: Variant, look: ButtonLook, glyph: impl IntoElement) -> Stateful<Div> {
    let size = variant.size();
    let disc = size * (1.0 - 0.03 * look.press.clamp(0.0, 1.0));
    let (bg, _) = colors(variant, look);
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
                .bg(bg)
                .child(glyph),
        )
        .children(bench::probe(format!("pip.{id}")))
}

/// La couleur du glyphe d'un bouton (le noir de l'ivoire, sinon le blanc).
pub fn glyph_color(variant: Variant, look: ButtonLook) -> Rgba {
    colors(variant, look).1
}

/// Un picto des coins (`h-4 w-4`).
pub fn corner_icon(which: Icon) -> impl IntoElement {
    icon(which, px(16.0), hex(0xFFFFFF))
}

/// Lire / pause (`size={24}`), plein comme tout le transport.
pub fn play_icon(paused: bool, color: Rgba) -> impl IntoElement {
    icon(if paused { Icon::PlayFill } else { Icon::PauseFill }, px(24.0), color)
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
    let black = |a: f32| -> Hsla { hex_alpha(0x000000, a).into() };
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

/// Le titre et le temps (`text-xs`, au bas de l'image, `inset-x-3 bottom-2.5`).
pub fn caption(title: &str, position: f64, duration: f64) -> impl IntoElement {
    let time = (duration > 0.0).then(|| {
        div()
            .flex_none()
            .text_color(hex_alpha(0xFFFFFF, 0.75))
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
        .text_size(px(12.0))
        .line_height(px(16.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(WEIGHT_MEDIUM)
                .text_color(hex_alpha(0xFFFFFF, 0.9))
                .child(title.to_owned()),
        )
        .children(time)
}

/// La progression au bas de l'image (3 px) : le rail s'efface avec le reste, le remplissage
/// reste — blanc à 90 % au verre natif, sinon le dégradé de jauge.
pub fn progress(level: f32, fraction: f32, plain: bool) -> impl IntoElement {
    let rail = if plain {
        hex_alpha(0xFFFFFF, 0.3)
    } else {
        hex_alpha(0x000000, 0.5)
    };
    let fill = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(relative(fraction.clamp(0.0, 1.0)));
    let fill = if plain {
        fill.bg(hex_alpha(0xFFFFFF, 0.9))
    } else {
        let (from, to) = progress_fill();
        fill.bg(linear_gradient(
            90.0,
            linear_color_stop(from, 0.0),
            linear_color_stop(to, 1.0),
        ))
    };
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(3.0))
        .child(div().absolute().inset_0().bg(rail).opacity(level))
        .child(fill)
}

/// Un rang de boutons espacés (`gap-1.5` en haut à droite, `gap-4` au centre).
pub fn row(gap: Pixels) -> Div {
    div().flex().items_center().gap(gap)
}

use gpui::prelude::FluentBuilder as _;
