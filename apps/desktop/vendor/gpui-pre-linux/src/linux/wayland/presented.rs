//! TENTACLE (retouche n° 2) — banc : l'heure où chaque image est ARRIVÉE à l'écran (`wp_presentation`), pour la sonde
//! de `gpui-pre-wgpu`. Rien n'est demandé au compositeur hors d'une mesure.
use std::time::Duration;

use gpui_wgpu::gpu_probe;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop, protocol::wl_surface::WlSurface};
use wayland_protocols::wp::presentation_time::client::{
    wp_presentation::WpPresentation,
    wp_presentation_feedback::{self, WpPresentationFeedback},
};

use super::client::{Globals, WaylandClientStatePtr};

/// L'image que ce dépôt va porter sera datée, si la sonde est allumée.
pub(super) fn ask(globals: &Globals, surface: &WlSurface) {
    if gpu_probe::on()
        && let Some(presentation) = &globals.presentation
    {
        presentation.feedback(surface, &globals.qh, surface.id().protocol_id());
    }
}

delegate_noop!(WaylandClientStatePtr: ignore WpPresentation);

impl Dispatch<WpPresentationFeedback, u32> for WaylandClientStatePtr {
    fn event(
        _: &mut Self,
        _: &WpPresentationFeedback,
        event: wp_presentation_feedback::Event,
        surface: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wp_presentation_feedback::Event::Presented {
                tv_sec_hi,
                tv_sec_lo,
                tv_nsec,
                refresh,
                ..
            } => {
                let seconds = (u64::from(tv_sec_hi) << 32) | u64::from(tv_sec_lo);
                let refresh = Duration::from_nanos(u64::from(refresh));
                gpu_probe::shown(*surface, Duration::new(seconds, tv_nsec), refresh);
            }
            wp_presentation_feedback::Event::Discarded => gpu_probe::discarded(*surface),
            _ => {}
        }
    }
}
