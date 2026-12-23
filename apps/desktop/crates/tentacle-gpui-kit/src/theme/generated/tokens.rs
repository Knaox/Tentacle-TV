//! GÉNÉRÉ par `apps/desktop/tools/gen-theme.py` depuis `apps/web/src/theme/tokens.css` — ne se retouche pas.
//! Le clair du bureau s'écarte du web là où `DESKTOP_LIGHT` le dit (D-47).
//! Un jeton CSS `--fill-soft` devient le champ `fill_soft` (couleur, ombre) ou la constante `FILL_SOFT`.
#![allow(unused_imports, clippy::excessive_precision, clippy::approx_constant)]

use gpui::Rgba;

use crate::theme::{GradientToken, ShadowLayer};

/// Les couleurs d'un schéma.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub surface_0: Rgba,
    pub surface_1: Rgba,
    pub surface_2: Rgba,
    pub surface_3: Rgba,
    pub surface_4: Rgba,
    pub surface_overlay: Rgba,
    pub surface_0_tint: Rgba,
    pub brand: Rgba,
    pub brand_light: Rgba,
    pub brand_dark: Rgba,
    pub brand_soft: Rgba,
    pub brand_glow: Rgba,
    pub brand_accent: Rgba,
    pub brand_accent_light: Rgba,
    pub brand_accent_dark: Rgba,
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub on_accent: Rgba,
    pub brand_mid: Rgba,
    pub brand_mid_deep: Rgba,
    pub brand_accent_deep: Rgba,
    pub brand_deep: Rgba,
    pub brand_accent_shadow: Rgba,
    pub octopus_tube: Rgba,
    pub octopus_tube_deep: Rgba,
    pub octopus_mid: Rgba,
    pub octopus_head_light: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_tertiary: Rgba,
    pub text_quaternary: Rgba,
    pub text_disabled: Rgba,
    pub cta_primary_bg: Rgba,
    pub cta_primary_bg_hover: Rgba,
    pub cta_primary_fg: Rgba,
    pub cta_secondary_bg: Rgba,
    pub cta_secondary_bg_hover: Rgba,
    pub cta_secondary_fg: Rgba,
    pub cta_ghost_bg: Rgba,
    pub cta_ghost_bg_hover: Rgba,
    pub cta_primary_border: Rgba,
    pub cta_brand_fg: Rgba,
    pub gauge_track: Rgba,
    pub border_subtle: Rgba,
    pub border_strong: Rgba,
    pub border_focus: Rgba,
    pub fill_faint: Rgba,
    pub fill_subtle: Rgba,
    pub fill_soft: Rgba,
    pub fill_medium: Rgba,
    pub fill_strong: Rgba,
    pub fill_shimmer: Rgba,
    pub glass_tint: Rgba,
    pub glass_tint_strong: Rgba,
    pub glass_panel: Rgba,
    pub glass_backdrop: Rgba,
    pub on_media_primary: Rgba,
    pub on_media_secondary: Rgba,
    pub on_media_shadow: Rgba,
    pub on_media_muted: Rgba,
    pub danger_surface: Rgba,
    pub danger_surface_hover: Rgba,
    pub danger_border: Rgba,
    pub status_success: Rgba,
    pub status_warning: Rgba,
    pub status_error: Rgba,
    pub status_info: Rgba,
    pub status_success_bg: Rgba,
    pub status_success_fg: Rgba,
    pub status_error_bg: Rgba,
    pub status_error_fg: Rgba,
    pub status_warning_bg: Rgba,
    pub status_warning_fg: Rgba,
    pub status_info_bg: Rgba,
    pub status_info_fg: Rgba,
    pub surface_modal: Rgba,
    pub surface_dropdown: Rgba,
    pub surface_sheet: Rgba,
    pub surface_toolbar: Rgba,
}

pub const DARK: Palette = Palette {
    surface_0: Rgba { r: 0.0431373, g: 0.0431373, b: 0.0470588, a: 1.0 },
    surface_1: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 1.0 },
    surface_2: Rgba { r: 0.105882, g: 0.105882, b: 0.117647, a: 1.0 },
    surface_3: Rgba { r: 0.141176, g: 0.141176, b: 0.156863, a: 1.0 },
    surface_4: Rgba { r: 0.188235, g: 0.188235, b: 0.211765, a: 1.0 },
    surface_overlay: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.6 },
    surface_0_tint: Rgba { r: 0.054902, g: 0.054902, b: 0.0627451, a: 1.0 },
    brand: Rgba { r: 0.545098, g: 0.360784, b: 0.964706, a: 1.0 },
    brand_light: Rgba { r: 0.654902, g: 0.545098, b: 0.980392, a: 1.0 },
    brand_dark: Rgba { r: 0.486275, g: 0.227451, b: 0.929412, a: 1.0 },
    brand_soft: Rgba { r: 0.545098, g: 0.360784, b: 0.964706, a: 0.15 },
    brand_glow: Rgba { r: 0.545098, g: 0.360784, b: 0.964706, a: 0.4 },
    brand_accent: Rgba { r: 0.92549, g: 0.282353, b: 0.6, a: 1.0 },
    brand_accent_light: Rgba { r: 0.956863, g: 0.447059, b: 0.713725, a: 1.0 },
    brand_accent_dark: Rgba { r: 0.858824, g: 0.152941, b: 0.466667, a: 1.0 },
    accent: Rgba { r: 0.898039, g: 0.54902, b: 0.941176, a: 1.0 },
    accent_soft: Rgba { r: 0.898039, g: 0.54902, b: 0.941176, a: 0.16 },
    on_accent: Rgba { r: 0.152941, g: 0.0235294, b: 0.180392, a: 1.0 },
    brand_mid: Rgba { r: 0.735294, g: 0.321569, b: 0.782353, a: 1.0 },
    brand_mid_deep: Rgba { r: 0.721569, g: 0.337255, b: 0.821569, a: 1.0 },
    brand_accent_deep: Rgba { r: 0.647843, g: 0.197647, b: 0.42, a: 1.0 },
    brand_deep: Rgba { r: 0.350118, g: 0.163765, b: 0.669176, a: 1.0 },
    brand_accent_shadow: Rgba { r: 0.573804, g: 0.175059, b: 0.372, a: 1.0 },
    octopus_tube: Rgba { r: 0.184784, g: 0.0864314, b: 0.353176, a: 1.0 },
    octopus_tube_deep: Rgba { r: 0.0778039, g: 0.0363922, b: 0.148706, a: 1.0 },
    octopus_mid: Rgba { r: 0.792353, g: 0.309804, b: 0.727647, a: 1.0 },
    octopus_head_light: Rgba { r: 0.775686, g: 0.704314, b: 0.987255, a: 1.0 },
    text_primary: Rgba { r: 0.956863, g: 0.94902, b: 0.933333, a: 1.0 },
    text_secondary: Rgba { r: 0.956863, g: 0.94902, b: 0.933333, a: 0.74 },
    text_tertiary: Rgba { r: 0.956863, g: 0.94902, b: 0.933333, a: 0.55 },
    text_quaternary: Rgba { r: 0.956863, g: 0.94902, b: 0.933333, a: 0.5 },
    text_disabled: Rgba { r: 0.956863, g: 0.94902, b: 0.933333, a: 0.24 },
    cta_primary_bg: Rgba { r: 0.956863, g: 0.94902, b: 0.933333, a: 1.0 },
    cta_primary_bg_hover: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    cta_primary_fg: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 1.0 },
    cta_secondary_bg: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.12 },
    cta_secondary_bg_hover: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.2 },
    cta_secondary_fg: Rgba { r: 0.956863, g: 0.94902, b: 0.933333, a: 1.0 },
    cta_ghost_bg: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.06 },
    cta_ghost_bg_hover: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.11 },
    cta_primary_border: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    cta_brand_fg: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    gauge_track: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.18 },
    border_subtle: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.08 },
    border_strong: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.16 },
    border_focus: Rgba { r: 0.898039, g: 0.54902, b: 0.941176, a: 0.9 },
    fill_faint: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.03 },
    fill_subtle: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.05 },
    fill_soft: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.09 },
    fill_medium: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.13 },
    fill_strong: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.24 },
    fill_shimmer: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.06 },
    glass_tint: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.72 },
    glass_tint_strong: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.86 },
    glass_panel: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 1.0 },
    glass_backdrop: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.6 },
    on_media_primary: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    on_media_secondary: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.8 },
    on_media_shadow: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.7 },
    on_media_muted: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.3 },
    danger_surface: Rgba { r: 0.937255, g: 0.266667, b: 0.266667, a: 0.1 },
    danger_surface_hover: Rgba { r: 0.937255, g: 0.266667, b: 0.266667, a: 0.22 },
    danger_border: Rgba { r: 0.937255, g: 0.266667, b: 0.266667, a: 0.2 },
    status_success: Rgba { r: 0.0627451, g: 0.72549, b: 0.505882, a: 1.0 },
    status_warning: Rgba { r: 0.960784, g: 0.619608, b: 0.0431373, a: 1.0 },
    status_error: Rgba { r: 0.937255, g: 0.266667, b: 0.266667, a: 1.0 },
    status_info: Rgba { r: 0.231373, g: 0.509804, b: 0.964706, a: 1.0 },
    status_success_bg: Rgba { r: 0.0627451, g: 0.72549, b: 0.505882, a: 0.15 },
    status_success_fg: Rgba { r: 0.203922, g: 0.827451, b: 0.6, a: 1.0 },
    status_error_bg: Rgba { r: 0.937255, g: 0.266667, b: 0.266667, a: 0.15 },
    status_error_fg: Rgba { r: 0.972549, g: 0.443137, b: 0.443137, a: 1.0 },
    status_warning_bg: Rgba { r: 0.960784, g: 0.619608, b: 0.0431373, a: 0.15 },
    status_warning_fg: Rgba { r: 0.984314, g: 0.74902, b: 0.141176, a: 1.0 },
    status_info_bg: Rgba { r: 0.231373, g: 0.509804, b: 0.964706, a: 0.15 },
    status_info_fg: Rgba { r: 0.376471, g: 0.647059, b: 0.980392, a: 1.0 },
    surface_modal: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 1.0 },
    surface_dropdown: Rgba { r: 0.117647, g: 0.117647, b: 0.133333, a: 1.0 },
    surface_sheet: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 1.0 },
    surface_toolbar: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.9 },
};

pub const LIGHT: Palette = Palette {
    surface_0: Rgba { r: 0.909804, g: 0.901961, b: 0.882353, a: 1.0 },
    surface_1: Rgba { r: 0.952941, g: 0.945098, b: 0.929412, a: 1.0 },
    surface_2: Rgba { r: 0.878431, g: 0.870588, b: 0.847059, a: 1.0 },
    surface_3: Rgba { r: 0.847059, g: 0.835294, b: 0.811765, a: 1.0 },
    surface_4: Rgba { r: 0.803922, g: 0.792157, b: 0.764706, a: 1.0 },
    surface_overlay: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.4 },
    surface_0_tint: Rgba { r: 0.890196, g: 0.882353, b: 0.862745, a: 1.0 },
    brand: Rgba { r: 0.486275, g: 0.227451, b: 0.929412, a: 1.0 },
    brand_light: Rgba { r: 0.545098, g: 0.360784, b: 0.964706, a: 1.0 },
    brand_dark: Rgba { r: 0.4, g: 0.188235, b: 0.760784, a: 1.0 },
    brand_soft: Rgba { r: 0.486275, g: 0.227451, b: 0.929412, a: 0.1 },
    brand_glow: Rgba { r: 0.486275, g: 0.227451, b: 0.929412, a: 0.25 },
    brand_accent: Rgba { r: 0.858824, g: 0.152941, b: 0.466667, a: 1.0 },
    brand_accent_light: Rgba { r: 0.92549, g: 0.282353, b: 0.6, a: 1.0 },
    brand_accent_dark: Rgba { r: 0.705882, g: 0.12549, b: 0.384314, a: 1.0 },
    accent: Rgba { r: 0.580392, g: 0.0980392, b: 0.623529, a: 1.0 },
    accent_soft: Rgba { r: 0.580392, g: 0.0980392, b: 0.623529, a: 0.1 },
    on_accent: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    brand_mid: Rgba { r: 0.672549, g: 0.190196, b: 0.698039, a: 1.0 },
    brand_mid_deep: Rgba { r: 0.662745, g: 0.235294, b: 0.680392, a: 1.0 },
    brand_accent_deep: Rgba { r: 0.601176, g: 0.107059, b: 0.326667, a: 1.0 },
    brand_deep: Rgba { r: 0.288, g: 0.135529, b: 0.547765, a: 1.0 },
    brand_accent_shadow: Rgba { r: 0.532471, g: 0.0948235, b: 0.289333, a: 1.0 },
    octopus_tube: Rgba { r: 0.152, g: 0.0715294, b: 0.289098, a: 1.0 },
    octopus_tube_deep: Rgba { r: 0.064, g: 0.0301176, b: 0.121725, a: 1.0 },
    octopus_mid: Rgba { r: 0.728431, g: 0.17902, b: 0.628627, a: 1.0 },
    octopus_head_light: Rgba { r: 0.704314, g: 0.58451, b: 0.977059, a: 1.0 },
    text_primary: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 1.0 },
    text_secondary: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.8 },
    text_tertiary: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.7 },
    text_quaternary: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.64 },
    text_disabled: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.32 },
    cta_primary_bg: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 1.0 },
    cta_primary_bg_hover: Rgba { r: 0.164706, g: 0.164706, b: 0.180392, a: 1.0 },
    cta_primary_fg: Rgba { r: 0.956863, g: 0.94902, b: 0.933333, a: 1.0 },
    cta_secondary_bg: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.08 },
    cta_secondary_bg_hover: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.14 },
    cta_secondary_fg: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 1.0 },
    cta_ghost_bg: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.04 },
    cta_ghost_bg_hover: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.08 },
    cta_primary_border: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
    cta_brand_fg: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    gauge_track: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.14 },
    border_subtle: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.09 },
    border_strong: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.18 },
    border_focus: Rgba { r: 0.580392, g: 0.0980392, b: 0.623529, a: 0.9 },
    fill_faint: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.03 },
    fill_subtle: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.045 },
    fill_soft: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.07 },
    fill_medium: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.11 },
    fill_strong: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.22 },
    fill_shimmer: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.06 },
    glass_tint: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.76 },
    glass_tint_strong: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.88 },
    glass_panel: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    glass_backdrop: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.4 },
    on_media_primary: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
    on_media_secondary: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.8 },
    on_media_shadow: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.7 },
    on_media_muted: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.3 },
    danger_surface: Rgba { r: 0.862745, g: 0.14902, b: 0.14902, a: 0.08 },
    danger_surface_hover: Rgba { r: 0.862745, g: 0.14902, b: 0.14902, a: 0.18 },
    danger_border: Rgba { r: 0.862745, g: 0.14902, b: 0.14902, a: 0.18 },
    status_success: Rgba { r: 0.0156863, g: 0.470588, b: 0.329412, a: 1.0 },
    status_warning: Rgba { r: 0.662745, g: 0.305882, b: 0.0313725, a: 1.0 },
    status_error: Rgba { r: 0.792157, g: 0.137255, b: 0.137255, a: 1.0 },
    status_info: Rgba { r: 0.141176, g: 0.372549, b: 0.886275, a: 1.0 },
    status_success_bg: Rgba { r: 0.0156863, g: 0.470588, b: 0.329412, a: 0.12 },
    status_success_fg: Rgba { r: 0.0156863, g: 0.423529, b: 0.305882, a: 1.0 },
    status_error_bg: Rgba { r: 0.792157, g: 0.137255, b: 0.137255, a: 0.12 },
    status_error_fg: Rgba { r: 0.709804, g: 0.105882, b: 0.105882, a: 1.0 },
    status_warning_bg: Rgba { r: 0.662745, g: 0.305882, b: 0.0313725, a: 0.12 },
    status_warning_fg: Rgba { r: 0.6, g: 0.278431, b: 0.0313725, a: 1.0 },
    status_info_bg: Rgba { r: 0.141176, g: 0.372549, b: 0.886275, a: 0.12 },
    status_info_fg: Rgba { r: 0.113725, g: 0.305882, b: 0.847059, a: 1.0 },
    surface_modal: Rgba { r: 0.952941, g: 0.945098, b: 0.929412, a: 1.0 },
    surface_dropdown: Rgba { r: 0.952941, g: 0.945098, b: 0.929412, a: 1.0 },
    surface_sheet: Rgba { r: 0.952941, g: 0.945098, b: 0.929412, a: 1.0 },
    surface_toolbar: Rgba { r: 0.952941, g: 0.945098, b: 0.929412, a: 0.9 },
};

/// Les ombres d'un schéma : les couches d'un `box-shadow`, dans l'ordre du CSS.
#[derive(Debug)]
pub struct Shadows {
    pub shadow_modal: &'static [ShadowLayer],
    pub shadow_dropdown: &'static [ShadowLayer],
    pub shadow_sheet: &'static [ShadowLayer],
    pub shadow_edge: &'static [ShadowLayer],
    pub shadow_image_edge: &'static [ShadowLayer],
    pub elev_1: &'static [ShadowLayer],
    pub elev_2: &'static [ShadowLayer],
    pub elev_3: &'static [ShadowLayer],
    pub elev_card_hover: &'static [ShadowLayer],
}

pub const DARK_SHADOWS: Shadows = Shadows {
    shadow_modal: &[ShadowLayer { x: 0.0, y: 4e+01, blur: 9e+01, spread: -2e+01, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.9 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.07 }, inset: false }],
    shadow_dropdown: &[ShadowLayer { x: 0.0, y: 2e+01, blur: 5e+01, spread: -1.4e+01, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.85 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.08 }, inset: false }],
    shadow_sheet: &[ShadowLayer { x: 0.0, y: -1.6e+01, blur: 4.8e+01, spread: -1.2e+01, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.7 }, inset: false }],
    shadow_edge: &[ShadowLayer { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.07 }, inset: true }],
    shadow_image_edge: &[ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.07 }, inset: true }],
    elev_1: &[ShadowLayer { x: 0.0, y: 2.0, blur: 8.0, spread: -2.0, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.5 }, inset: false }],
    elev_2: &[ShadowLayer { x: 0.0, y: 1e+01, blur: 2.6e+01, spread: -1e+01, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.7 }, inset: false }],
    elev_3: &[ShadowLayer { x: 0.0, y: 2.4e+01, blur: 6e+01, spread: -2e+01, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.9 }, inset: false }],
    elev_card_hover: &[ShadowLayer { x: 0.0, y: 1.8e+01, blur: 3.6e+01, spread: -1.6e+01, color: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.9 }, inset: false }],
};

pub const LIGHT_SHADOWS: Shadows = Shadows {
    shadow_modal: &[ShadowLayer { x: 0.0, y: 3.2e+01, blur: 8e+01, spread: -2.4e+01, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.3 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.08 }, inset: false }],
    shadow_dropdown: &[ShadowLayer { x: 0.0, y: 1.6e+01, blur: 4e+01, spread: -1.4e+01, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.22 }, inset: false }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.07 }, inset: false }],
    shadow_sheet: &[ShadowLayer { x: 0.0, y: -1.2e+01, blur: 4e+01, spread: -1.2e+01, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.18 }, inset: false }],
    shadow_edge: &[ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.05 }, inset: true }],
    shadow_image_edge: &[ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.08 }, inset: true }],
    elev_1: &[ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.06 }, inset: false }, ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.08 }, inset: false }],
    elev_2: &[ShadowLayer { x: 0.0, y: 6.0, blur: 1.6e+01, spread: -6.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.14 }, inset: false }, ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.06 }, inset: false }],
    elev_3: &[ShadowLayer { x: 0.0, y: 1.8e+01, blur: 4.4e+01, spread: -1.6e+01, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.22 }, inset: false }, ShadowLayer { x: 0.0, y: 2.0, blur: 8.0, spread: 0.0, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.06 }, inset: false }],
    elev_card_hover: &[ShadowLayer { x: 0.0, y: 1.8e+01, blur: 3.6e+01, spread: -1.6e+01, color: Rgba { r: 0.0745098, g: 0.0745098, b: 0.0823529, a: 0.32 }, inset: false }],
};

/// Les dégradés d'un schéma (`linear-gradient`).
#[derive(Debug)]
pub struct Gradients {
    pub cta_brand_gradient: GradientToken,
    pub gauge_gradient: GradientToken,
}

pub const DARK_GRADIENTS: Gradients = Gradients {
    cta_brand_gradient: GradientToken { angle_deg: 120.0, stops: &[(Rgba { r: 0.486275, g: 0.227451, b: 0.929412, a: 1.0 }, 0.0), (Rgba { r: 0.858824, g: 0.152941, b: 0.466667, a: 1.0 }, 1.0)] },
    gauge_gradient: GradientToken { angle_deg: 90.0, stops: &[(Rgba { r: 0.545098, g: 0.360784, b: 0.964706, a: 1.0 }, 0.0), (Rgba { r: 0.92549, g: 0.282353, b: 0.6, a: 1.0 }, 1.0)] },
};

pub const LIGHT_GRADIENTS: Gradients = Gradients {
    cta_brand_gradient: GradientToken { angle_deg: 120.0, stops: &[(Rgba { r: 0.4, g: 0.188235, b: 0.760784, a: 1.0 }, 0.0), (Rgba { r: 0.705882, g: 0.12549, b: 0.384314, a: 1.0 }, 1.0)] },
    gauge_gradient: GradientToken { angle_deg: 90.0, stops: &[(Rgba { r: 0.486275, g: 0.227451, b: 0.929412, a: 1.0 }, 0.0), (Rgba { r: 0.858824, g: 0.152941, b: 0.466667, a: 1.0 }, 1.0)] },
};

pub const BLUR_OVERLAY: f32 = 24.000;
pub const BLUR_MODAL: f32 = 20.000;
pub const BLUR_DROPDOWN: f32 = 12.000;
pub const BLUR_SHEET: f32 = 16.000;
pub const LOGO_SIZE_SM: f32 = 28.000;
pub const LOGO_SIZE_MD: f32 = 36.000;
pub const LOGO_SIZE_LG: f32 = 56.000;
pub const LOGO_SIZE_XL: f32 = 96.000;
pub const EASE_OUT: [f32; 4] = [0.2300, 1.0000, 0.3200, 1.0000];
pub const EASE_IN_OUT: [f32; 4] = [0.7700, 0.0000, 0.1750, 1.0000];
pub const EASE_SPRING: [f32; 4] = [0.3400, 1.5600, 0.6400, 1.0000];
pub const EASE_DRAWER: [f32; 4] = [0.3200, 0.7200, 0.0000, 1.0000];
pub const DURATION_INSTANT_MS: f32 = 120.0;
pub const DURATION_FAST_MS: f32 = 160.0;
pub const DURATION_BASE_MS: f32 = 220.0;
pub const DURATION_SLOW_MS: f32 = 320.0;
pub const DURATION_PAGE_MS: f32 = 140.0;
pub const DURATION_PRESS_MS: f32 = 120.0;
pub const DURATION_HOVER_MS: f32 = 160.0;
pub const DURATION_MENU_IN_MS: f32 = 180.0;
pub const DURATION_MENU_OUT_MS: f32 = 120.0;
pub const DURATION_CARD_MS: f32 = 220.0;
pub const DURATION_SHEET_IN_MS: f32 = 320.0;
pub const DURATION_SHEET_OUT_MS: f32 = 200.0;
pub const PRESS_SCALE: f32 = 0.9700;
pub const CARD_HOVER_SCALE: f32 = 1.0300;
pub const HOVER_DELAY_MS: f32 = 800.0;
pub const HOVER_SCALE: f32 = 1.5000;
pub const TOPNAV_HEIGHT: f32 = 68.000;
pub const TOPNAV_HEIGHT_MOBILE: f32 = 56.000;
pub const TABBAR_HEIGHT: f32 = 64.000;
pub const ROW_GUTTER_MOBILE: f32 = 16.000;
pub const ROW_GUTTER_DESKTOP: f32 = 56.000;
pub const RADIUS_XS: f32 = 4.000;
pub const RADIUS_SM: f32 = 6.000;
pub const RADIUS_MD: f32 = 10.000;
pub const RADIUS_LG: f32 = 12.000;
pub const RADIUS_XL: f32 = 16.000;
pub const RADIUS_2XL: f32 = 20.000;
pub const RADIUS_3XL: f32 = 24.000;
pub const RADIUS_PILL: f32 = 9999.000;

/// Ce que le générateur ne type pas (dégradés, piles de polices…) : (jeton, sombre, clair).
pub const RAW: &[(&str, &str, &str)] = &[
    ("--brand-rgb", "139, 92, 246", "124, 58, 237"),
    ("--brand-accent-rgb", "236, 72, 153", "219, 39, 119"),
    ("--accent-rgb", "229, 140, 240", "148, 25, 159"),
    ("--scrim-media-rgb", "0, 0, 0", "0, 0, 0"),
    ("--font-display", "\"Bricolage Grotesque Variable\", \"Figtree Variable\", \"Inter Variable\", system-ui, -apple-system, \"Segoe UI\", sans-serif", "\"Bricolage Grotesque Variable\", \"Figtree Variable\", \"Inter Variable\", system-ui, -apple-system, \"Segoe UI\", sans-serif"),
    ("--font-text", "\"Figtree Variable\", \"Inter Variable\", \"Inter\", system-ui, -apple-system, \"Segoe UI\", sans-serif", "\"Figtree Variable\", \"Inter Variable\", \"Inter\", system-ui, -apple-system, \"Segoe UI\", sans-serif"),
];
