//! Le THÈME du bureau : les jetons de la référence (`apps/web/src/theme/tokens.css`), SOMBRE et
//! CLAIR, GÉNÉRÉS (`apps/desktop/tools/gen-theme.py`), REPEINTS par la PEAU en cours (« Mue ») : cinq
//! nombres pour toute la palette, au thème de l'utilisateur ou au film à l'écran (`live.rs`). La peau, les
//! thèmes et les couleurs d'une image sont des règles du MOTEUR, partagées avec le mobile
//! (`tentacle_core::appearance`) ; ici, elles se portent et se peignent (`repaint.rs`, `dress.rs`).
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
mod action;
pub mod choice;
mod dress;
pub mod emoji;
pub mod extract;
pub mod film;
mod fonts;
pub mod live;
mod metrics;
mod motion;
pub mod oklch;
mod repaint;
mod scope;
pub mod skin;
pub mod themes;
mod titles;
mod typography;

use std::sync::atomic::{AtomicU8, Ordering};

use gpui::{App, Rgba};

pub use action::Action;
pub use dress::FilmMode;
pub use fonts::install;
pub use generated::tokens::{Gradients, Palette, Shadows};
pub use metrics::*;
pub use motion::*;
pub use repaint::SkinPalettes;
pub use scope::{Scope, Scoped, in_scope, scoped, silent};
pub use skin::Skin;
pub use titles::*;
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

/// Les couleurs d'un schéma donné, dans la peau en cours (une surface posée sur une image : toujours
/// sombre). Sur une VIDÉO : `scoped(Scope::Video, …)`, du graphite neutre.
#[inline]
pub fn palette_of(mode: ThemeMode) -> Palette {
    dress::with(|dress| *dress.palette(mode))
}

/// Les couleurs du schéma courant, là où l'on dessine (`scope.rs`). Une VALEUR : à relire à chaque
/// rendu, jamais à garder d'une image à l'autre.
#[inline]
pub fn palette() -> Palette {
    let mode = mode();
    dress::with(|dress| *dress.palette(mode))
}

/// Écrit-on ici en sombre sur clair ? Le schéma, sauf sur une vidéo, sombre dans les deux.
pub fn reads_light() -> bool {
    palette().surface_0.g > 0.5
}

/// Celles de la PAGE, d'où qu'on les demande : ce qui est derrière une plaque (`paint::frost`).
pub(crate) fn page_palette() -> Palette {
    *dress::worn().page.palette(mode())
}

/// L'aplat de la page en mode sombre : le fond d'une scène toujours sombre (`page::claim_dark_scene`).
pub(crate) fn dark_page_ground() -> gpui::Rgba {
    dress::worn().page.palette(ThemeMode::Dark).surface_0
}

/// Le remplissage des gestes principaux, là où l'on dessine.
pub fn action() -> Action {
    let mode = mode();
    dress::with(|dress| dress.action(mode))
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
    fn the_text_turns_with_the_ground() {
        let (dark, light) = (palette_of(ThemeMode::Dark), palette_of(ThemeMode::Light));
        assert!(dark.surface_0.r < 0.15 && light.surface_0.r > 0.85);
        assert!(dark.text_primary.r > 0.9 && light.text_primary.r < 0.2);
    }
}
