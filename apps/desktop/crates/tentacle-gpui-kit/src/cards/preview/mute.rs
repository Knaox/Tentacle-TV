//! LE BOUTON DU SON d'une bande-annonce : le seul élément qu'elle ajoute à sa carte, dans le coin de l'image. Du
//! graphite et du blanc, dans les deux schémas : ce qui est posé sur une vidéo ne suit ni le thème ni le film.
use gpui::{App, ClickEvent, SharedString, Stateful, Window, div, prelude::*, px};

use super::metrics::MuteMetrics;
use crate::components::tip;
use crate::theme;
use crate::{Icon, i18n, icon};

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub fn mute_button(id: SharedString, m: &MuteMetrics, muted: bool, on_click: Click) -> Stateful<gpui::Div> {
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
        .tooltip(tip(i18n::tr(key)))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .child(icon(glyph, px(side * 0.44), theme::hex(0xFFFFFF)))
}
