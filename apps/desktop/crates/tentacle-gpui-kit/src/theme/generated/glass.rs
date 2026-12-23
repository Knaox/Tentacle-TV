//! GÉNÉRÉ par `apps/desktop/tools/gen-theme.py` depuis `apps/web/src/theme/liquidGlassTokens.css` — ne se retouche pas.
//! Le clair du bureau s'écarte du web là où `DESKTOP_LIGHT` le dit (D-47).
//! Un jeton CSS `--fill-soft` devient le champ `fill_soft` (couleur, ombre) ou la constante `FILL_SOFT`.
#![allow(unused_imports, clippy::excessive_precision, clippy::approx_constant)]

use gpui::Rgba;

use crate::theme::{GradientToken, ShadowLayer};

/// Les couleurs d'un schéma.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub lg_label_on_prominent: Rgba,
    pub lg_glyph_on_dark: Rgba,
    pub lg_glyph_on_dark_secondary: Rgba,
    pub lg_glyph_on_light: Rgba,
    pub lg_glyph_on_light_secondary: Rgba,
    pub lg_danger_on_dark: Rgba,
    pub lg_danger_on_light: Rgba,
    pub lg_regular_fill: Rgba,
    pub lg_clear_fill: Rgba,
    pub lg_thick_fill: Rgba,
    pub lg_clear_dim: Rgba,
    pub lg_scrim: Rgba,
    pub lg_rim: Rgba,
    pub lg_specular_strong: Rgba,
    pub lg_specular_soft: Rgba,
    pub lg_highlight: Rgba,
    pub lg_inner_glow: Rgba,
    pub lg_edge: Rgba,
    pub lg_native_tint_regular: Rgba,
    pub lg_native_tint_clear: Rgba,
}

pub const DARK: Palette = Palette {
    lg_label_on_prominent: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    lg_glyph_on_dark: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.96 },
    lg_glyph_on_dark_secondary: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.74 },
    lg_glyph_on_light: Rgba { r: 0.0470588, g: 0.0470588, b: 0.0705882, a: 0.88 },
    lg_glyph_on_light_secondary: Rgba { r: 0.0470588, g: 0.0470588, b: 0.0705882, a: 0.62 },
    lg_danger_on_dark: Rgba { r: 1.0, g: 0.705882, b: 0.670588, a: 1.0 },
    lg_danger_on_light: Rgba { r: 0.431373, g: 0.0431373, b: 0.0627451, a: 1.0 },
    lg_regular_fill: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.04 },
    lg_clear_fill: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.0 },
    lg_thick_fill: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.07 },
    lg_clear_dim: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    lg_scrim: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.32 },
    lg_rim: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.1 },
    lg_specular_strong: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.22 },
    lg_specular_soft: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.1 },
    lg_highlight: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.12 },
    lg_inner_glow: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    lg_edge: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.12 },
    lg_native_tint_regular: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    lg_native_tint_clear: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
};

pub const LIGHT: Palette = Palette {
    lg_label_on_prominent: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    lg_glyph_on_dark: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.96 },
    lg_glyph_on_dark_secondary: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.74 },
    lg_glyph_on_light: Rgba { r: 0.0470588, g: 0.0470588, b: 0.0705882, a: 0.88 },
    lg_glyph_on_light_secondary: Rgba { r: 0.0470588, g: 0.0470588, b: 0.0705882, a: 0.62 },
    lg_danger_on_dark: Rgba { r: 1.0, g: 0.705882, b: 0.670588, a: 1.0 },
    lg_danger_on_light: Rgba { r: 0.431373, g: 0.0431373, b: 0.0627451, a: 1.0 },
    lg_regular_fill: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.16 },
    lg_clear_fill: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.04 },
    lg_thick_fill: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.32 },
    lg_clear_dim: Rgba { r: 0.0431373, g: 0.0431373, b: 0.0627451, a: 0.0 },
    lg_scrim: Rgba { r: 0.0431373, g: 0.0431373, b: 0.0627451, a: 0.18 },
    lg_rim: Rgba { r: 0.0431373, g: 0.0431373, b: 0.0627451, a: 0.06 },
    lg_specular_strong: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    lg_specular_soft: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    lg_highlight: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.35 },
    lg_inner_glow: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    lg_edge: Rgba { r: 0.0431373, g: 0.0431373, b: 0.0627451, a: 0.08 },
    lg_native_tint_regular: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    lg_native_tint_clear: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
};

/// Les ombres d'un schéma : les couches d'un `box-shadow`, dans l'ordre du CSS.
#[derive(Debug)]
pub struct Shadows {
    pub lg_glyph_shadow_on_dark: &'static [ShadowLayer],
    pub lg_glyph_shadow_on_light: &'static [ShadowLayer],
    pub lg_label_shadow: &'static [ShadowLayer],
    pub lg_media_label_shadow: &'static [ShadowLayer],
    pub lg_shadow_contact: &'static [ShadowLayer],
    pub lg_shadow_float: &'static [ShadowLayer],
    pub lg_shadow_raised: &'static [ShadowLayer],
}

pub const DARK_SHADOWS: Shadows = Shadows {
    lg_glyph_shadow_on_dark: &[ShadowLayer { x: 0.0, y: 0.0, blur: 1.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.3 }, inset: false }, ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.42 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 1.2e+01, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.26 }, inset: false }],
    lg_glyph_shadow_on_light: &[ShadowLayer { x: 0.0, y: 0.0, blur: 1.0, spread: 0.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.45 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 1.2e+01, spread: 0.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.55 }, inset: false }],
    lg_label_shadow: &[ShadowLayer { x: 0.0, y: 0.0, blur: 1.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.3 }, inset: false }, ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.42 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 1.2e+01, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.26 }, inset: false }],
    lg_media_label_shadow: &[ShadowLayer { x: 0.0, y: 0.0, blur: 1.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.3 }, inset: false }, ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.42 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 1.2e+01, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.26 }, inset: false }],
    lg_shadow_contact: &[ShadowLayer { x: 0.0, y: 0.5, blur: 1.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.14 }, inset: false }],
    lg_shadow_float: &[ShadowLayer { x: 0.0, y: 6.0, blur: 2.2e+01, spread: -8.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.3 }, inset: false }],
    lg_shadow_raised: &[ShadowLayer { x: 0.0, y: 1.6e+01, blur: 4.4e+01, spread: -1.4e+01, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.4 }, inset: false }],
};

pub const LIGHT_SHADOWS: Shadows = Shadows {
    lg_glyph_shadow_on_dark: &[ShadowLayer { x: 0.0, y: 0.0, blur: 1.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.3 }, inset: false }, ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.42 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 1.2e+01, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.26 }, inset: false }],
    lg_glyph_shadow_on_light: &[ShadowLayer { x: 0.0, y: 0.0, blur: 1.0, spread: 0.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.45 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 1.2e+01, spread: 0.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.55 }, inset: false }],
    lg_label_shadow: &[ShadowLayer { x: 0.0, y: 0.0, blur: 1.0, spread: 0.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.45 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 1.2e+01, spread: 0.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.55 }, inset: false }],
    lg_media_label_shadow: &[ShadowLayer { x: 0.0, y: 0.0, blur: 1.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.3 }, inset: false }, ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.42 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 1.2e+01, spread: 0.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.26 }, inset: false }],
    lg_shadow_contact: &[ShadowLayer { x: 0.0, y: 0.5, blur: 1.0, spread: 0.0, color: Rgba { r: 0.0431373, g: 0.0431373, b: 0.0627451, a: 0.08 }, inset: false }],
    lg_shadow_float: &[ShadowLayer { x: 0.0, y: 6.0, blur: 2e+01, spread: -8.0, color: Rgba { r: 0.0431373, g: 0.0431373, b: 0.0627451, a: 0.16 }, inset: false }],
    lg_shadow_raised: &[ShadowLayer { x: 0.0, y: 1.6e+01, blur: 4e+01, spread: -1.4e+01, color: Rgba { r: 0.0431373, g: 0.0431373, b: 0.0627451, a: 0.22 }, inset: false }],
};

/// Les dégradés d'un schéma (`linear-gradient`).
#[derive(Debug)]
pub struct Gradients {
}

pub const DARK_GRADIENTS: Gradients = Gradients {
};

pub const LIGHT_GRADIENTS: Gradients = Gradients {
};

pub const LG_THICK_BLUR: f32 = 14.000;
pub const LG_HOVER_BRIGHTNESS: f32 = 1.0800;
pub const LG_OPACITY_PRESSED: f32 = 0.8600;
pub const LG_OPACITY_DISABLED: f32 = 0.4500;
pub const LG_REGULAR_BLUR: f32 = 3.000;
pub const LG_CLEAR_BLUR: f32 = 1.500;
pub const LG_TINTED_BLUR: f32 = 3.000;
pub const LG_PROMINENT_BLUR: f32 = 3.000;
pub const LG_REGULAR_SATURATE: f32 = 1.2500;
pub const LG_CLEAR_SATURATE: f32 = 1.2500;
pub const LG_TINTED_SATURATE: f32 = 1.2500;
pub const LG_PROMINENT_SATURATE: f32 = 1.3000;
pub const LG_REGULAR_BRIGHTNESS: f32 = 1.0400;
pub const LG_CLEAR_BRIGHTNESS: f32 = 1.0200;
pub const LG_TINTED_BRIGHTNESS: f32 = 1.0200;
pub const LG_PROMINENT_BRIGHTNESS: f32 = 1.0000;
pub const LG_REFRACTION_REGULAR: f32 = 0.6000;
pub const LG_REFRACTION_CLEAR: f32 = 0.8000;
pub const LG_REFRACTION_TINTED: f32 = 0.6000;
pub const LG_REFRACTION_PROMINENT: f32 = 0.5000;
pub const LG_BEZEL_RATIO: f32 = 0.6000;
pub const LG_BEZEL_MIN: f32 = 8.000;
pub const LG_BEZEL_MAX: f32 = 22.000;
pub const LG_DISPERSION: f32 = 0.1000;
pub const LG_LIGHT_ANGLE: f32 = -18.0000;
pub const LG_SPECULAR_FACING: f32 = 0.9000;
pub const LG_SPECULAR_OPPOSITE: f32 = 0.2500;
pub const LG_SPECULAR_BASE: f32 = 0.0000;
pub const LG_SPECULAR_GLOW: f32 = 0.2200;
pub const LG_EDGE_WIDTH: f32 = 1.0000;
pub const LG_EDGE_GAIN: f32 = 0.7000;
pub const LG_EDGE_WHITE: f32 = 0.0800;
pub const LG_RIM_WIDTH: f32 = 1.000;
pub const LG_RADIUS_XS: f32 = 8.000;
pub const LG_RADIUS_SM: f32 = 12.000;
pub const LG_RADIUS_MD: f32 = 16.000;
pub const LG_RADIUS_LG: f32 = 22.000;
pub const LG_RADIUS_XL: f32 = 28.000;
pub const LG_RADIUS_CAPSULE: f32 = 9999.000;
pub const LG_THICKNESS_THIN: f32 = 1.000;
pub const LG_THICKNESS_REGULAR: f32 = 2.000;
pub const LG_THICKNESS_THICK: f32 = 3.000;
pub const LG_DURATION_PRESS_MS: f32 = 110.0;
pub const LG_DURATION_HOVER_MS: f32 = 180.0;
pub const LG_DURATION_APPEAR_MS: f32 = 280.0;
pub const LG_DURATION_DISAPPEAR_MS: f32 = 180.0;
pub const LG_EASE_OUT: [f32; 4] = [0.2000, 0.9000, 0.3000, 1.0000];

/// Ce que le générateur ne type pas (dégradés, piles de polices…) : (jeton, sombre, clair).
pub const RAW: &[(&str, &str, &str)] = &[
    ("--lg-light-rgb", "255, 255, 255", "255, 255, 255"),
    ("--lg-shade-rgb", "0, 0, 0", "11, 11, 16"),
    ("--lg-tint-brand", "rgba(, 0.32)", "rgba(, 0.32)"),
    ("--lg-tint-accent", "rgba(, 0.26)", "rgba(, 0.26)"),
    ("--lg-tint-gradient", "linear-gradient(135deg, rgba(, 0.26) 0%, rgba(, 0.2) 100%)", "linear-gradient(135deg, rgba(, 0.2) 0%, rgba(, 0.16) 100%)"),
    ("--lg-prominent-gradient", "linear-gradient(135deg, rgba(, 0.72) 0%, rgba(, 0.64) 100%)", "linear-gradient(135deg, rgba(, 0.78) 0%, rgba(, 0.72) 100%)"),
    ("--lg-label", "", ""),
    ("--lg-label-secondary", "", ""),
    ("--lg-glyph-filter-on-dark", "drop-shadow(0 1px 2px rgba(0, 0, 0, 0.45))", "drop-shadow(0 1px 2px rgba(0, 0, 0, 0.45))"),
    ("--lg-glyph-filter-on-light", "drop-shadow(0 0 3px rgba(255, 255, 255, 0.6))", "drop-shadow(0 0 3px rgba(255, 255, 255, 0.6))"),
    ("--lg-glyph-shadow", "drop-shadow(0 1px 2px rgba(0, 0, 0, 0.45))", "drop-shadow(0 0 3px rgba(255, 255, 255, 0.6))"),
    ("--lg-media-glyph-shadow", "drop-shadow(0 1px 2px rgba(0, 0, 0, 0.45))", "drop-shadow(0 1px 2px rgba(0, 0, 0, 0.45))"),
    ("--lg-vibrancy-blend", "plus-lighter", "multiply"),
    ("--lg-tinted-fill", "linear-gradient(135deg, rgba(, 0.26) 0%, rgba(, 0.2) 100%)", "linear-gradient(135deg, rgba(, 0.2) 0%, rgba(, 0.16) 100%)"),
    ("--lg-prominent-fill", "linear-gradient(135deg, rgba(, 0.72) 0%, rgba(, 0.64) 100%)", "linear-gradient(135deg, rgba(, 0.78) 0%, rgba(, 0.72) 100%)"),
    ("--lg-tinted-accent-fill", "rgba(, 0.26)", "rgba(, 0.26)"),
    ("--lg-prominent-accent-fill", "rgba(, 0.7)", "rgba(, 0.7)"),
    ("--lg-media-dim", "rgba(, 0)", "rgba(, 0)"),
    ("--lg-light-x", "30%", "30%"),
    ("--lg-light-y", "0%", "0%"),
    ("--lg-corner-shape", "squircle", "squircle"),
    ("--lg-native-tint-tinted", "rgba(, 0.38)", "rgba(, 0.26)"),
    ("--lg-native-tint-prominent", "rgba(, 0.86)", "rgba(, 0.86)"),
    ("--lg-native-tint-tinted-accent", "rgba(, 0.34)", "rgba(, 0.24)"),
    ("--lg-native-tint-prominent-accent", "rgba(, 0.84)", "rgba(, 0.86)"),
];
