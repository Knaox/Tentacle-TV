//! Les pastilles de l'écoute : d'où vient le titre, sa qualité en entier, et « Depuis cet appareil » quand la
//! copie gardée joue.
use gpui::{Div, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

use crate::data::models::{AudioFormat, Track};
use crate::theme as oc;

fn chip(glyph: Icon, label: String, ink: gpui::Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .h(px(22.0))
        .items_center()
        .gap_1()
        .rounded(theme::RADIUS_SM)
        .bg(oc::palette().base.fill_soft)
        .px_2()
        .text_size(px(12.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(ink)
        .child(icon(glyph, px(12.0), ink))
        .child(label)
}

pub fn chips(track: &Track, format: Option<&AudioFormat>, from_device: bool) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    let availability = match track.availability.as_str() {
        "library" => Some((Icon::Books, p.status_success_fg)),
        "cache" => Some((Icon::Lightning, oc.accent)),
        "pending" => Some((Icon::Clock, p.status_warning_fg)),
        "remote" => Some((Icon::Cloud, p.text_tertiary)),
        _ => None,
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .children(
            availability
                .map(|(glyph, ink)| chip(glyph, t!(&format!("music:availability.{}", track.availability)), ink)),
        )
        .children(format.and_then(super::format_badge::full_badge))
        .children(from_device.then(|| {
            let label = t!("musicOffline:player.fromDevice");
            chip(Icon::DownloadSimpleFill, label, p.status_success_fg)
        }))
}
