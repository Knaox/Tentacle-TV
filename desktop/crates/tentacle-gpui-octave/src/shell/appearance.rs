//! L'APPARENCE d'Octave (`theme/octaveAppearance.ts`, `displayedSurface.ts`) : « Apparence
//! d'Octave » (`tentacle_octave_theme` : `same` — comme Tentacle, le défaut —, `light`, `dark`).
//! Tant qu'Octave est à l'écran, le thème AFFICHÉ suit le sien ; en le quittant, celui de Tentacle
//! revient. Le réglage de Tentacle n'est jamais écrit.

use gpui::{App, Global};
use tentacle_gpui_kit::device;
use tentacle_gpui_kit::theme::{self, ThemeMode};

/// Clé de stockage de l'appareil : ne jamais la renommer.
pub const OCTAVE_THEME_KEY: &str = "tentacle_octave_theme";

/// Le thème de Tentacle d'avant l'entrée (rendu à la sortie).
struct Saved(Option<ThemeMode>);

impl Global for Saved {}

fn wanted(cx: &App) -> Option<ThemeMode> {
    match device::get(OCTAVE_THEME_KEY, cx).as_deref() {
        Some("light") => Some(ThemeMode::Light),
        Some("dark") => Some(ThemeMode::Dark),
        _ => None,
    }
}

/// Octave paraît : son apparence s'applique (si elle n'est pas « comme Tentacle »).
pub fn enter(cx: &mut App) {
    let Some(mode) = wanted(cx) else { return };
    if cx.try_global::<Saved>().is_none_or(|saved| saved.0.is_none()) {
        cx.set_global(Saved(Some(theme::mode())));
    }
    if theme::mode() != mode {
        theme::set_mode(mode, cx);
    }
}

/// Octave quitte l'écran : le thème de Tentacle revient.
pub fn leave(cx: &mut App) {
    let Some(mode) = cx.try_global::<Saved>().and_then(|saved| saved.0) else {
        return;
    };
    cx.set_global(Saved(None));
    if theme::mode() != mode {
        theme::set_mode(mode, cx);
    }
}
