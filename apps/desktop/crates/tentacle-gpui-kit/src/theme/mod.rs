//! Le THÈME du bureau : les jetons de la référence (`apps/web/src/theme/tokens.css`), SOMBRE et
//! CLAIR, GÉNÉRÉS (`apps/desktop/tools/gen-theme.py`) — jamais une valeur recopiée à la main.
//!
//! ```ignore
//! use tentacle_gpui_kit::theme::{self, TextScaleExt};
//! div().bg(theme::palette().surface_2).rounded(theme::RADIUS_LG).shadow(theme::elev_2())
//!     .text_color(theme::palette().text_primary).text_scale(theme::HEADING_2)
//! ```
//!
//! Le schéma est celui de TOUTE l'app (un interrupteur par processus) : `theme::palette()` le lit
//! sans contexte ; `theme::set_mode(…, cx)` le change et redessine toutes les fenêtres.

// Générés : `cargo fmt` n'y touche pas (`gen-theme.py --check` compare à l'octet près).
mod generated {
    #[rustfmt::skip]
    pub mod glass;
    #[rustfmt::skip]
    pub mod tokens;
}
pub mod emoji;
mod fonts;
mod metrics;
mod motion;
mod typography;

use std::sync::atomic::{AtomicU8, Ordering};

use gpui::{App, Rgba};

pub use fonts::install;
pub use generated::tokens::{Gradients, Palette, Shadows};
pub use metrics::*;
pub use motion::*;
pub use typography::*;

/// Les jetons bruts (nombres) tels que le CSS les donne : `tokens::DURATION_CARD_MS`…
pub mod tokens {
    pub use super::generated::tokens::*;
}

/// Les jetons du verre (`liquidGlassTokens.css`) : couleurs, ombres, mesures des deux schémas.
pub mod glass {
    pub use super::generated::glass::*;
}

/// Une couche d'un `box-shadow` CSS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLayer {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
    pub inset: bool,
}

/// Un `linear-gradient` CSS : son angle et ses arrêts (couleur, position de 0 à 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientToken {
    pub angle_deg: f32,
    pub stops: &'static [(Rgba, f32)],
}

/// Le schéma de couleurs de l'interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

static MODE: AtomicU8 = AtomicU8::new(0);

/// Le schéma courant.
pub fn mode() -> ThemeMode {
    if MODE.load(Ordering::Relaxed) == 1 {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    }
}

/// Change le schéma de toute l'app, en direct : toutes les fenêtres se redessinent.
pub fn set_mode(mode: ThemeMode, cx: &mut App) {
    MODE.store(u8::from(mode == ThemeMode::Light), Ordering::Relaxed);
    cx.refresh_windows();
}

/// Les couleurs d'un schéma donné (une surface qui ne suit pas l'app : le lecteur, toujours sombre).
pub fn palette_of(mode: ThemeMode) -> &'static Palette {
    match mode {
        ThemeMode::Dark => &generated::tokens::DARK,
        ThemeMode::Light => &generated::tokens::LIGHT,
    }
}

/// Sous le verre, en sombre, la page prend l'ENCRE de la maquette (`paneShell.css` :
/// `:root[data-liquid-glass="native"]:not([data-theme="light"]) { --surface-0: #07050c }`) — celle
/// sur laquelle le fond d'ambiance se pose (`paint::ambient`).
const DARK_GLASS: Palette = Palette {
    surface_0: hex(0x07050c),
    ..generated::tokens::DARK
};

/// Les couleurs du schéma courant.
pub fn palette() -> &'static Palette {
    if mode() == ThemeMode::Dark && crate::glass::enabled() {
        &DARK_GLASS
    } else {
        palette_of(mode())
    }
}

/// Les ombres du schéma courant (couches CSS ; `theme::box_shadow(…)` pour GPUI).
pub fn shadows() -> &'static Shadows {
    match mode() {
        ThemeMode::Dark => &generated::tokens::DARK_SHADOWS,
        ThemeMode::Light => &generated::tokens::LIGHT_SHADOWS,
    }
}

/// Les dégradés du schéma courant.
pub fn gradients() -> &'static Gradients {
    match mode() {
        ThemeMode::Dark => &generated::tokens::DARK_GRADIENTS,
        ThemeMode::Light => &generated::tokens::LIGHT_GRADIENTS,
    }
}

/// Une couleur `#RRGGBB` LITTÉRALE — seulement là où le CSS de la référence l'écrit en dur
/// (`rgba(11, 11, 12, 0.58)` d'un bouton sur image) ; tout le reste se lit dans `palette()`.
pub const fn hex(value: u32) -> Rgba {
    hex_alpha(value, 1.0)
}

/// `#RRGGBB` et une opacité — l'équivalent d'un `rgba(r, g, b, a)` CSS.
pub const fn hex_alpha(value: u32, alpha: f32) -> Rgba {
    Rgba {
        r: ((value >> 16) & 0xff) as f32 / 255.0,
        g: ((value >> 8) & 0xff) as f32 / 255.0,
        b: (value & 0xff) as f32 / 255.0,
        a: alpha,
    }
}

/// Le voile d'un média (`--scrim-media-rgb` : noir dans les deux schémas) à cette opacité.
pub fn scrim_media(alpha: f32) -> Rgba {
    Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: alpha,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_typed_durations_are_the_generated_tokens() {
        assert_eq!(DURATION_CARD.as_millis() as f32, tokens::DURATION_CARD_MS);
        assert_eq!(DURATION_PAGE.as_millis() as f32, tokens::DURATION_PAGE_MS);
        assert_eq!(DURATION_MENU_IN.as_millis() as f32, tokens::DURATION_MENU_IN_MS);
        assert_eq!(HOVER_DELAY.as_millis() as f32, tokens::HOVER_DELAY_MS);
    }

    #[test]
    fn the_light_scheme_is_a_warm_paper_and_the_dark_one_an_ink() {
        let (dark, light) = (palette_of(ThemeMode::Dark), palette_of(ThemeMode::Light));
        assert!(dark.surface_0.r < 0.1 && light.surface_0.r > 0.9);
        // Le texte s'inverse avec le fond.
        assert!(dark.text_primary.r > 0.9 && light.text_primary.r < 0.2);
    }
}
