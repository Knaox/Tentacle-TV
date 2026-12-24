//! Les jetons d'Octave : tout dérive des jetons de Tentacle (`tentacle_gpui_kit::theme`), aux couleurs du
//! LIEU où l'on dessine (`theme::scoped`). À LIRE AU RENDU : la pochette, le thème, le schéma les changent.
//!
//! La pochette éclaire l'app comme le film éclaire la page : ses couleurs sont celles de la page
//! (`cover::wear`), la barre de lecture comprise.

use gpui::{BoxShadow, Hsla, Pixels, Rgba, point, px};
use tentacle_gpui_kit::theme::{self, Palette};

/// Les couleurs d'Octave là où l'on dessine.
#[derive(Clone, Copy)]
pub struct OcPalette {
    /// La palette de Tentacle dessous (texte, remplissages, bordures…).
    pub base: Palette,
    /// Ce qui flotte (menu, bulle).
    pub ink_menu: Rgba,
    pub hover: Rgba,
    pub selected: Rgba,
    pub line: Rgba,
    pub accent: Rgba,
    pub accent_soft: Rgba,
}

/// Les jetons du lieu.
pub fn palette() -> OcPalette {
    let base = theme::palette();
    OcPalette {
        base,
        ink_menu: base.surface_dropdown,
        hover: base.fill_subtle,
        selected: base.fill_soft,
        line: base.border_subtle,
        accent: base.accent,
        accent_soft: base.accent_soft,
    }
}

// ── Les formes ───────────────────────────────────────────────────────────────
pub const RADIUS_ART_SM: Pixels = theme::RADIUS_SM;
/// Une pochette (`.cov`), une rangée de titre (`.trk`).
pub const RADIUS_ART: Pixels = px(12.0);
/// Une grande pochette, une carte de mix.
pub const RADIUS_ART_LG: Pixels = px(18.0);
pub const RADIUS_PANEL: Pixels = px(22.0);
pub const RADIUS_DOCK: Pixels = px(24.0);
/// Une entrée de liste, une ligne de menu.
pub const RADIUS_NAV: Pixels = px(10.0);

// ── La mise en page ──────────────────────────────────────────────────────────
/// La file d'attente, flottante à droite.
pub const QUEUE_WIDTH: Pixels = px(348.0);
pub const DOCK_HEIGHT: Pixels = px(78.0);
/// L'écart de la barre de lecture à la colonne et au bord droit, puis au bas de la fenêtre.
pub const DOCK_SIDE: Pixels = px(16.0);
pub const DOCK_BOTTOM: Pixels = px(12.0);
/// La place que la barre de lecture prend au bas de la page.
pub const DOCK_ROOM: Pixels = px(78.0 + 12.0 + 26.0);
pub const RAIL_HEIGHT: Pixels = px(4.0);
pub const THUMB_SIZE: Pixels = px(12.0);

// ── Les ombres ───────────────────────────────────────────────────────────────
fn shadow(y: f32, blur: f32, spread: f32, color: Rgba) -> BoxShadow {
    BoxShadow {
        color: Hsla::from(color),
        offset: point(px(0.0), px(y)),
        // Le CSS donne le flou en « 2σ » ; GPUI prend σ (même règle que `ShadowLayer::to_gpui`).
        blur_radius: px(blur / 2.0),
        spread_radius: px(spread),
        inset: false,
    }
}

fn dark_or(light: f32, dark: f32) -> Rgba {
    if theme::reads_light() {
        theme::hex_alpha(0x131315, light)
    } else {
        theme::hex_alpha(0x000000, dark)
    }
}

/// Sous une pochette de carte.
pub fn shadow_art() -> Vec<BoxShadow> {
    vec![shadow(10.0, 24.0, -14.0, dark_or(0.3, 0.7))]
}

/// Sous la pochette d'une scène.
pub fn shadow_art_lg() -> Vec<BoxShadow> {
    vec![shadow(24.0, 60.0, -20.0, dark_or(0.36, 0.7))]
}

/// Sous le bouton Lecture.
pub fn shadow_play() -> Vec<BoxShadow> {
    vec![shadow(6.0, 16.0, -8.0, dark_or(0.35, 0.6))]
}

/// Sous ce qui flotte sur la page : la barre de lecture, la file (`.dock`).
pub fn shadow_float() -> Vec<BoxShadow> {
    vec![shadow(18.0, 50.0, -18.0, dark_or(0.35, 0.7))]
}

/// Sous un menu.
pub fn shadow_menu() -> Vec<BoxShadow> {
    theme::shadow_dropdown()
}
