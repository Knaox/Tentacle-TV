//! « Tenir à jour les playlists gardées » des Réglages d'Octave — `offline/autosync/AutoSyncSetting.tsx`
//! (variante « section ») : le libellé, l'aide, l'interrupteur. Seulement là où le compte de l'appareil garde
//! la bibliothèque (`surface.library` : jamais une session de profil).

use gpui::{AnyElement, App, div, prelude::*, px};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};

use crate::data::{offline, offline_sync};

/// Le contenu de la dalle, ou rien hors de la portée.
pub fn fields(cx: &mut App) -> Option<AnyElement> {
    let kept = offline::kept(cx)?;
    if !kept.visible || !kept.surface["library"].as_bool().unwrap_or(false) {
        return None;
    }
    let p = theme::palette();
    let on = offline_sync::on(cx);
    Some(
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap_4()
            .p_5()
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(WEIGHT_MEDIUM)
                            .text_color(p.text_primary)
                            .child(t!("musicOffline:autosync.label")),
                    )
                    .child(
                        div()
                            .mt_1()
                            .text_xs()
                            .line_height(px(19.5))
                            .text_color(p.text_tertiary)
                            .child(t!("musicOffline:autosync.hint")),
                    ),
            )
            .child(Switch::new("octave-autosync-switch", on).on_change(|on, _, cx| offline_sync::set(on, cx)))
            .into_any_element(),
    )
}
