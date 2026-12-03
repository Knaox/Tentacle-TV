//! Le BADGE du débogage sur la vidéo : « HDR », « SDR », « HDR → SDR » ou « HDR ? », petit, à
//! l'ENCRE (jamais en verre), dans le coin haut droit pendant une lecture. Le lecteur dit quoi
//! écrire (`kit::debug::shown_badge`, d'après le COUPLE source / sortie) ; la coquille le pose
//! au-dessus de tout, que le panneau soit ouvert, fermé ou retiré avec les commandes.
use gpui::{App, FontWeight, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::debug::{BadgeTone, DebugBadge};
use tentacle_gpui_kit::device;
use tentacle_gpui_kit::theme::hex_alpha;

use super::views::{FG, FG_2, FG_3, MONO, OK, WARN};

/// Le choix de l'appareil (`"0"` : retiré) ; affiché d'office.
const KEY: &str = "tentacle_debug_badge_hdr";

pub fn wanted(cx: &App) -> bool {
    device::get(KEY, cx).as_deref() != Some("0")
}

pub fn set_wanted(on: bool, cx: &App) {
    device::set(KEY, if on { "1" } else { "0" }, cx);
}

/// Le badge, aux marges de l'habillage du lecteur (20 du haut, 24 du côté).
pub fn element(badge: &DebugBadge) -> Stateful<gpui::Div> {
    let (dot, text) = match badge.tone {
        BadgeTone::Good => (OK, FG),
        BadgeTone::Plain => (FG_3, FG_2),
        BadgeTone::Warn => (WARN, FG),
        BadgeTone::Unknown => (FG_3, FG),
    };
    div()
        .id("dbg-badge")
        .absolute()
        .top(px(20.0))
        .right(px(24.0))
        .children(tentacle_gpui_kit::bench::probe("dbg-badge"))
        .h(px(22.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(px(6.0))
        // L'encre du lecteur (`playerGlassDim.css` : un aplat à 0,74), jamais du verre.
        .bg(hex_alpha(0x0C0C11, 0.74))
        .font_family(MONO)
        .text_size(px(11.0))
        .font_weight(FontWeight::BOLD)
        .text_color(text)
        .child(div().size(px(6.0)).rounded(px(3.0)).bg(dot))
        .child(badge.label.clone())
        .tooltip(tentacle_gpui_kit::components::tip(format!(
            "Débogage — {}",
            badge.detail
        )))
}
