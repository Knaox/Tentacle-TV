//! Les BOUTONS du lecteur : des ronds d'encre de 52 (`.btn.r.big.inkb`), une icône de 20, blanche.
//! L'encre s'éclaircit au survol ; un bouton dont le panneau est ouvert s'inverse, blanc, comme tout ce
//! qui est choisi dans le lecteur. À l'appui, le rond se resserre (GPUI n'a pas d'échelle d'élément :
//! la boîte rétrécit autour de son centre, l'icône garde sa taille).
//!
//! Et les PILULES posées sur la vidéo : la blanche (le geste principal), la grise.

use std::sync::Arc;

use gpui::{
    App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_BOLD, WEIGHT_EXTRABOLD, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, motion};

use super::tip::tip;
use super::tokens::{HOVER, ROUND, fg, ink, ink_hover, on_white, white_hover};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Plain,
    /// Son panneau est ouvert.
    Open,
}

impl Tone {
    pub fn open(open: bool) -> Self {
        if open { Self::Open } else { Self::Plain }
    }

    fn ink(self) -> Rgba {
        match self {
            Self::Plain => fg(),
            Self::Open => on_white(),
        }
    }
}

/// Un rond de `size`, sur son `fill` au repos ; le geste se pose sur ce qu'il rend.
pub fn round_of(
    window: &mut Window,
    cx: &mut App,
    id: &'static str,
    size: Pixels,
    fill: (Rgba, Rgba),
    glyph: impl IntoElement,
    title: Option<SharedString>,
) -> Stateful<Div> {
    let key = |scope: &'static str| ElementId::NamedChild(Arc::new(id.into()), scope.into());
    let (level, track) = motion::hover(key("round-hover"), (HOVER, HOVER), theme::ease_css(), window, cx);
    let (pressing, press) = motion::press(key("round-press"), window, cx);
    let button = div()
        .id(id)
        .relative()
        .flex_none()
        .size(size)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .bg(motion::mix_rgba(fill.0, fill.1, level))
        .on_hover(track)
        .child(glyph)
        .children(bench::probe(format!("player.{id}")))
        .when_some(title, |button, title| button.tooltip(tip(title)));
    motion::press_round(button, f32::from(size), pressing, press)
}

/// Un rond d'encre du lecteur.
pub fn round(
    window: &mut Window,
    cx: &mut App,
    id: &'static str,
    glyph: impl IntoElement,
    title: Option<SharedString>,
    tone: Tone,
) -> Stateful<Div> {
    let fill = match tone {
        Tone::Plain => (ink(), ink_hover()),
        Tone::Open => (fg(), white_hover()),
    };
    round_of(window, cx, id, ROUND, fill, glyph, title)
}

/// Le bouton du son : sans encre à lui — la pilule qui le porte a la sienne —, un voile au survol.
pub fn sound_button(volume: f64, muted: bool, title: SharedString, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let speaker = glyph(super::row::volume_icon(volume, muted), Tone::Plain);
    let veil = (hex_alpha(0xFFFFFF, 0.0), super::tokens::veil());
    round_of(window, cx, "mute", ROUND, veil, speaker, Some(title))
}

/// L'icône d'un rond (20).
pub fn glyph(which: Icon, tone: Tone) -> impl IntoElement {
    icon(which, px(20.0), tone.ink())
}

/// Un mot au centre d'un rond : la définition servie (« 1080p »).
pub fn word(text: SharedString, tone: Tone) -> impl IntoElement {
    div()
        .text_color(tone.ink())
        .text_size(px(if text.len() > 4 { 13.0 } else { 15.0 }))
        .line_height(px(20.0))
        .font_weight(WEIGHT_BOLD)
        .whitespace_nowrap()
        .child(text)
}

/// Reculer, avancer : la flèche en arc (24) et le nombre de secondes en son centre.
pub fn skip_glyph(arc: Icon, seconds: u32) -> impl IntoElement {
    div().relative().size(px(24.0)).child(icon(arc, px(24.0), fg())).child(
        div()
            .absolute()
            .inset_0()
            .pt(px(3.4))
            .flex()
            .items_center()
            .justify_center()
            .text_color(fg())
            .text_size(px(8.6))
            .line_height(px(8.6))
            .font_weight(WEIGHT_EXTRABOLD)
            .child(seconds.to_string()),
    )
}

/// Un point sur un rond : des sous-titres sont affichés, un message attend.
pub fn dot() -> impl IntoElement {
    div()
        .absolute()
        .top(px(13.0))
        .right(px(12.0))
        .size(px(7.0))
        .rounded(theme::RADIUS_PILL)
        .bg(fg())
}

/// Une petite marque au bord d'un rond (« 1.5x », « 3 »).
pub fn badge(label: impl Into<SharedString>) -> impl IntoElement {
    div()
        .absolute()
        .top(px(1.0))
        .right(px(-3.0))
        .min_w(px(17.0))
        .px(px(5.0))
        .flex()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(fg())
        .text_color(on_white())
        .text_size(px(10.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_BOLD)
        .font_features(super::tokens::tabular_nums())
        .child(label.into())
}

/// Une pilule posée sur la vidéo (`.btn`, 44 de haut, 15 / 650) : `primary`, blanche ; sinon grise.
pub fn pill(button: Stateful<Div>, label: impl IntoElement, primary: bool) -> Stateful<Div> {
    let (fill, hover, text) = if primary {
        (fg(), white_hover(), on_white())
    } else {
        (hex_alpha(0xFFFFFF, 0.2), hex_alpha(0xFFFFFF, 0.32), fg())
    };
    button
        .relative()
        .flex_none()
        .h(px(44.0))
        .px(px(20.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(9.0))
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .bg(fill)
        .hover(move |style| style.bg(hover))
        .text_color(text)
        .text_size(px(15.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_650)
        .whitespace_nowrap()
        .child(label)
}
