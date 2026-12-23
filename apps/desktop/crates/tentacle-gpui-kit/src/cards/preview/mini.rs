//! LA BANDE-ANNONCE EN PLEINE CARTE (`.tvv`) : la vidéo remplit la carte — sur l'image fixe du titre tant
//! qu'elle n'a pas la sienne —, un voile au pied, le titre, les gestes, le son en haut à droite. Dans une
//! rangée elle couvre la carte ouverte ; au-dessus d'une grille, elle flotte. TOUJOURS du graphite neutre et
//! du blanc, dans les deux schémas : ce qui est posé sur une vidéo ne suit ni le thème ni le film.
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, SharedString, Stateful, Window, div, linear_color_stop,
    linear_gradient, point, prelude::*, px,
};

use super::metrics::MiniMetrics;
use super::motion::MiniPhase;
use crate::cards::clip::CardClip;
use crate::cards::tip;
use crate::components::title;
use crate::images::{ImageBox, Placeholder};
use crate::theme::{self, Scope, TitleSize};
use crate::{Icon, i18n, icon};

/// Le fond sous la vidéo tant qu'elle n'a pas d'image.
const GROUND: u32 = 0x0E0E10;
/// Le voile du pied (`rgb(10 10 12 / .9)`).
const VEIL: u32 = 0x0A0A0C;
/// En deçà de cette largeur (une vignette), pas de titre : il est sous la carte.
const COMPACT: f32 = 340.0;
/// Les marges des mots et des gestes.
const PAD: f32 = 14.0;
const PAD_COMPACT: f32 = 10.0;

/// La place des gestes, dans une carte large de `width` ; `stars` : les étoiles sont à leur droite. PUR.
pub fn gestures_room(width: f32, stars: bool) -> f32 {
    match (width < COMPACT, stars) {
        (true, _) => width - PAD_COMPACT * 2.0,
        (false, true) => width - PAD * 2.0 - 104.0,
        (false, false) => width - PAD * 2.0,
    }
}

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Ce que la carte porte pendant sa bande-annonce.
pub struct MiniParts {
    /// L'image fixe du titre (son fond), sous la vidéo, et sa taille de décodage : celle de la scène
    /// FINALE (celle que `still.rs` a fait décoder d'avance).
    pub backdrop_url: Option<String>,
    pub backdrop_size: Option<gpui::Size<gpui::Pixels>>,
    /// L'élément vidéo (il remplit la scène) et l'avancée de son fondu.
    pub video: Option<AnyElement>,
    pub video_fade: f32,
    pub muted: bool,
    pub on_mute: Click,
    /// La réglette du volume, à gauche du rond du son.
    pub volume: super::volume::VolumeParts,
    pub tray: Div,
    pub stars: Option<AnyElement>,
    pub name: String,
    /// Les faits, quand rien ne les a dits avant (au-dessus d'une grille).
    pub lines: Vec<Div>,
}

fn shadow(color: gpui::Rgba, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    }
}

/// Le bouton du son, au coin de la vidéo (`.snd`).
fn sound_button(id: SharedString, m: &MiniMetrics, muted: bool, on_click: Click) -> Stateful<Div> {
    let (glyph, key) = if muted {
        (Icon::SpeakerX, "trailerPreview:unmute")
    } else {
        (Icon::SpeakerHighFill, "trailerPreview:mute")
    };
    let side = m.mute;
    let pressed = side * theme::PRESS_SCALE;
    let mark = crate::bench::probe(id.clone());
    div()
        .id(id)
        .children(mark)
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(side))
        .rounded(theme::RADIUS_PILL)
        .bg(theme::hex_alpha(0x141416, 0.66))
        .hover(|style| style.bg(theme::hex_alpha(0x2C2C30, 0.8)))
        .active(move |style| style.size(px(pressed)))
        .cursor_pointer()
        .tooltip(tip::text(i18n::tr(key)))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .child(icon(glyph, px(side * 0.44), theme::hex(0xFFFFFF)))
}

/// La carte à cette taille : `width` × `height` à cet instant. `floating` : au-dessus d'une grille, elle
/// porte son ombre.
pub fn mini_card(
    key: &str,
    (width, height): (f32, f32),
    phase: MiniPhase,
    parts: MiniParts,
    floating: bool,
) -> theme::Scoped {
    theme::scoped(Scope::Video, || face(key, (width, height), phase, parts, floating))
}

fn face(key: &str, (width, height): (f32, f32), phase: MiniPhase, parts: MiniParts, floating: bool) -> Div {
    let m = MiniMetrics::of(width);
    let clip = CardClip::new(theme::RADIUS_LG);
    let compact = width < COMPACT;
    let backdrop = ImageBox::new(SharedString::from(format!("mini-backdrop-{key}")), parts.backdrop_url)
        .placeholder(Placeholder::None)
        .rounded(clip.radius())
        .eager();
    let backdrop = match parts.backdrop_size {
        Some(size) => backdrop.display_size(size),
        None => backdrop,
    };
    let veil = |alpha: f32, at: f32| linear_color_stop(theme::hex_alpha(VEIL, alpha), at);
    let foot = (height * 0.62).min(if compact { 90.0 } else { 150.0 });
    let pad = if compact { PAD_COMPACT } else { PAD };
    let words = (!compact).then(|| {
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .mb(px(9.0))
            .child(
                title(parts.name, TitleSize::D3)
                    .max_width(px(width - pad * 2.0))
                    .color(theme::hex(0xFFFFFF)),
            )
            .children(parts.lines)
    });
    let controls = div()
        .absolute()
        .left(px(pad))
        .right(px(pad))
        .bottom(px(if compact { 10.0 } else { 16.0 }))
        // Ils montent de 6 points en paraissant.
        .mb(px(-6.0 * (1.0 - phase.content)))
        .opacity(phase.content)
        .children(words)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(parts.tray)
                .children(parts.stars.filter(|_| !compact)),
        );
    let sound = div()
        .absolute()
        .inset_0()
        .opacity(phase.content)
        .child(super::volume::sound_group(
            SharedString::from(format!("card.{key}.mini.sound-group")),
            &m,
            sound_button(
                SharedString::from(format!("card.{key}.mini.sound")),
                &m,
                parts.muted,
                parts.on_mute,
            ),
            parts.volume,
        ));
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(clip.radius())
        .bg(theme::hex(GROUND))
        .opacity(phase.fade)
        .when(floating, |card| {
            card.shadow(vec![
                shadow(theme::hex_alpha(0x000000, 0.85), 28.0, 60.0, -20.0),
                shadow(theme::hex_alpha(0xFFFFFF, 0.08), 0.0, 0.0, 1.0),
            ])
        })
        .child(div().absolute().inset_0().child(backdrop))
        .children(
            parts
                .video
                .map(|video| div().absolute().inset_0().opacity(parts.video_fade).child(video)),
        )
        .child(
            clip.bottom(px(foot))
                .bg(linear_gradient(180.0, veil(0.0, 0.0), veil(0.9, 1.0))),
        )
        .child(controls)
        .child(sound)
}
