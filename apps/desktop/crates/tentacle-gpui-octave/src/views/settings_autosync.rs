//! « Tenir à jour les playlists gardées » des Réglages d'Octave — `offline/autosync/AutoSyncSetting.tsx`
//! (variante « section ») : le libellé, l'aide, l'interrupteur. Seulement là où le compte de l'appareil garde
//! la bibliothèque (`surface.library` : jamais une session de profil).

use gpui::{AnyElement, App, IntoElement};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::t;

use super::settings_line::line;
use crate::data::{offline, offline_sync};

/// Le contenu de la dalle, ou rien hors de la portée.
pub fn fields(cx: &mut App) -> Option<AnyElement> {
    let kept = offline::kept(cx)?;
    if !kept.visible || !kept.surface["library"].as_bool().unwrap_or(false) {
        return None;
    }
    let switch =
        Switch::new("octave-autosync-switch", offline_sync::on(cx)).on_change(|on, _, cx| offline_sync::set(on, cx));
    Some(
        line(
            t!("musicOffline:autosync.label"),
            t!("musicOffline:autosync.hint"),
            switch,
        )
        .into_any_element(),
    )
}
