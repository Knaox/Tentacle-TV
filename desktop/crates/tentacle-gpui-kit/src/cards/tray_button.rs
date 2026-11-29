//! Le BOUTON rond du plateau d'une carte (`CardTrayParts.tsx`) : son apparence, son survol et son
//! appui en transition, son infobulle. Le plateau (`tray.rs`) les range dans l'ordre du modèle.
use gpui::{App, Div, Rgba, SharedString, Stateful, Window, div, prelude::*};

use super::frame::Scale;
use super::tip;
use super::tray::{Click, TraySize};
use crate::theme;
use crate::{Icon, icon};

/// `bg-[rgba(19,19,21,0.9)]` : la capsule du plateau, écrite en dur par le web.
pub(super) const TRAY_INK: Rgba = theme::hex_alpha(0x131315, 0.9);

pub(super) struct Tone {
    pub(super) rest: Option<Rgba>,
    pub(super) hover: Rgba,
    pub(super) ink: Rgba,
    pub(super) hover_ink: Rgba,
}

/// L'apparence d'un bouton du plateau : son glyphe, ses teintes, son libellé.
pub(super) struct Look {
    pub(super) glyph: Icon,
    pub(super) tone: Tone,
    pub(super) label: String,
}

/// Un bouton rond du plateau : survol (`hover:bg-white/10`), appui (`--press-scale`), infobulle.
pub(super) fn tray_button(
    id: SharedString,
    (s, size): (Scale, TraySize),
    look: Look,
    on_click: Click,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let Look { glyph, tone, label } = look;
    let side = size.button() * s.0;
    let (pressing, press) = crate::motion::press(SharedString::from(format!("{id}.press")), window, cx);
    // Le survol en TRANSITION (`transition-colors` 160 ms de la référence), jamais un saut.
    let (level, track) = crate::motion::hover(
        id.clone(),
        (theme::DURATION_HOVER, theme::DURATION_HOVER),
        theme::ease_css(),
        window,
        cx,
    );
    let rest = tone.rest.unwrap_or(Rgba { a: 0.0, ..tone.hover });
    let ink = crate::motion::mix_rgba(tone.ink, tone.hover_ink, level);
    let glyph_size = s.px(size.glyph());
    let mark = crate::bench::probe(id.clone());
    let button = div()
        .id(id)
        .relative()
        .children(mark)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        // La taille et l'appui (`--press-scale` en transition) : `motion::press_round` plus bas.
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .bg(crate::motion::mix_rgba(rest, tone.hover, level))
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .tooltip(tip::text(label))
        .on_click(move |event, window, cx| {
            // Le clic d'un bouton n'est pas celui de la carte.
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .child(icon(glyph, glyph_size, ink));
    crate::motion::press_round(button, side, pressing, press)
}
