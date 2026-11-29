//! Les BOUTONS des capsules (`.lgp-btn`, `playerGlassButtons.css`) : un rond de 40 px, le glyphe
//! blanc ; au survol un voile clair (0,14) ; lecture / pause porte le sien d'emblée (0,16, 0,26
//! au survol) — jamais un disque blanc ; un bouton dont le menu est ouvert garde le voile.
//! À l'appui, le rond se resserre (`.pl-btn:active` : `scale(var(--press-scale))` en
//! `--duration-press`, `--ease-out`) : GPUI n'a pas d'échelle d'élément, la boîte rétrécit autour de
//! son centre (`motion::press_round`), le glyphe garde sa taille.

use std::sync::Arc;

use gpui::{
    App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_gpui_kit::theme::{self, WEIGHT_EXTRABOLD};
use tentacle_gpui_kit::{Icon, bench, components, icon, motion};

use super::tokens::{CAPS_BUTTON, LG_HOVER, fg, veil_hover, veil_main, veil_main_hover};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    /// Lecture / pause : le voile clair d'emblée.
    Main,
    /// `aria-expanded="true"` : le menu de ce bouton est ouvert.
    Open,
}

/// Un bouton de capsule de `size` points ; `tip` : le texte de l'attribut `title` de la référence.
pub fn ink_button(
    window: &mut Window,
    cx: &mut App,
    id: &'static str,
    size: Pixels,
    glyph: impl IntoElement,
    tip: Option<SharedString>,
    tone: Tone,
) -> Stateful<Div> {
    let (rest, hover) = match tone {
        Tone::Plain => (None, veil_hover()),
        Tone::Main => (Some(veil_main()), veil_main_hover()),
        Tone::Open => (Some(veil_main()), veil_main()),
    };
    // `background-color var(--lg-duration-hover) ease` : le fond glisse du repos au survol.
    let key = ElementId::NamedChild(Arc::new(id.into()), "ink-hover".into());
    let (level, track) = motion::hover(key, (LG_HOVER, LG_HOVER), theme::ease_css(), window, cx);
    let clear = Rgba { a: 0.0, ..hover };
    let bg = motion::mix_rgba(rest.unwrap_or(clear), hover, level);
    let press_key = ElementId::NamedChild(Arc::new(id.into()), "ink-press".into());
    let (pressing, press) = motion::press(press_key, window, cx);
    let mut button = div()
        .id(id)
        .relative()
        .flex_none()
        .size(size)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .bg(bg)
        .on_hover(track)
        .child(glyph)
        .children(bench::probe(format!("player.{id}")));
    if let Some(tip) = tip {
        button = button.tooltip(components::tip(tip));
    }
    motion::press_round(button, f32::from(size), pressing, press)
}

/// Un bouton d'une capsule (40 px).
pub fn caps_button(
    window: &mut Window,
    cx: &mut App,
    id: &'static str,
    glyph: impl IntoElement,
    tip: Option<SharedString>,
    tone: Tone,
) -> Stateful<Div> {
    ink_button(window, cx, id, CAPS_BUTTON, glyph, tip, tone)
}

/// Un glyphe de 20 px (`h-5 w-5`), blanc.
pub fn glyph(which: Icon) -> impl IntoElement {
    icon(which, px(20.0), fg())
}

/// Reculer / avancer (`skipGlyphs.tsx`) : la flèche en arc, de 24 px, et le nombre de secondes
/// au centre (8,6 px, graisse 800, ligne de base à 16,2 / 24).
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

/// `.lgp-dot` : le point ivoire en haut à droite d'un bouton (7 px, à 7 px des bords).
pub fn dot() -> impl IntoElement {
    div()
        .absolute()
        .top(px(7.0))
        .right(px(7.0))
        .size(px(7.0))
        .rounded(theme::RADIUS_PILL)
        // `background-color: #f4f2ee`.
        .bg(theme::hex(0xF4F2EE))
}

/// `.lgp-badge` : la pastille du taux de lecture sur le bouton de vitesse (ivoire, 9 / 700).
pub fn rate_badge(rate: f64) -> impl IntoElement {
    div()
        .absolute()
        .top(px(1.0))
        .right(px(-1.0))
        .px(px(4.0))
        .rounded(theme::RADIUS_PILL)
        // `background-color: #f4f2ee; color: #131315`.
        .bg(theme::hex(0xF4F2EE))
        .text_color(theme::hex(0x131315))
        .text_size(px(9.0))
        .line_height(px(14.0))
        .font_weight(tentacle_gpui_kit::theme::WEIGHT_BOLD)
        .font_features(super::tokens::tabular_nums())
        .child(super::quality::format_rate(rate))
}
