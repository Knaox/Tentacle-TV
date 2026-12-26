//! LA PALETTE d'une peau dans un schéma (sombre ou clair) : un rôle, une couleur. Les noms sont ceux du
//! bureau (`theme::palette()`), en camelCase par la porte ; le calcul est dans `paint.rs`.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::color::Srgb;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AppearancePalette")]
pub struct Palette {
    /// La page, puis ce qui s'élève d'elle : 1 un panneau, 2 une surface posée dessus, 3 et 4 plus loin.
    pub surface_0: Srgb,
    pub surface_0_tint: Srgb,
    pub surface_1: Srgb,
    pub surface_2: Srgb,
    pub surface_3: Srgb,
    pub surface_4: Srgb,
    /// Le voile derrière une feuille ou une modale.
    pub surface_overlay: Srgb,
    pub surface_modal: Srgb,
    pub surface_sheet: Srgb,
    pub surface_dropdown: Srgb,
    pub surface_toolbar: Srgb,
    /// La teinte du verre du BUREAU, posée sur un flou ; pour un téléphone, voir `glass`.
    pub glass_tint: Srgb,
    pub glass_tint_strong: Srgb,
    pub glass_panel: Srgb,
    pub glass_backdrop: Srgb,
    pub text_primary: Srgb,
    pub text_secondary: Srgb,
    pub text_tertiary: Srgb,
    pub text_quaternary: Srgb,
    /// Sous 4,5:1, exprès : une commande éteinte seulement, jamais un texte à lire.
    pub text_disabled: Srgb,
    /// La couleur vive, un voile d'elle derrière une étiquette, et l'encre qui se pose sur elle.
    pub accent: Srgb,
    pub accent_soft: Srgb,
    pub on_accent: Srgb,
    /// Un bouton plein à l'encre ; la puce choisie.
    pub cta_primary_bg: Srgb,
    pub cta_primary_bg_hover: Srgb,
    pub cta_primary_fg: Srgb,
    pub cta_secondary_bg: Srgb,
    pub cta_secondary_bg_hover: Srgb,
    pub cta_secondary_fg: Srgb,
    pub cta_ghost_bg: Srgb,
    pub cta_ghost_bg_hover: Srgb,
    pub gauge_track: Srgb,
    pub border_subtle: Srgb,
    pub border_strong: Srgb,
    pub border_focus: Srgb,
    /// Les voiles posés sur une surface, du plus léger au plus franc.
    pub fill_faint: Srgb,
    pub fill_subtle: Srgb,
    pub fill_soft: Srgb,
    pub fill_medium: Srgb,
    pub fill_strong: Srgb,
    pub fill_shimmer: Srgb,
    /// Le violet et le rose de la marque, à la teinte de cette peau.
    pub brand: Srgb,
    pub brand_light: Srgb,
    pub brand_dark: Srgb,
    pub brand_soft: Srgb,
    pub brand_glow: Srgb,
    pub brand_accent: Srgb,
    pub brand_accent_light: Srgb,
    pub brand_accent_dark: Srgb,
    pub brand_mid: Srgb,
    pub brand_mid_deep: Srgb,
    pub brand_accent_deep: Srgb,
    pub brand_deep: Srgb,
    pub brand_accent_shadow: Srgb,
    /// Les états, les mêmes dans toutes les peaux : `…_bg` le fond d'une étiquette, `…_fg` son texte.
    pub status_success: Srgb,
    pub status_success_bg: Srgb,
    pub status_success_fg: Srgb,
    pub status_warning: Srgb,
    pub status_warning_bg: Srgb,
    pub status_warning_fg: Srgb,
    pub status_error: Srgb,
    pub status_error_bg: Srgb,
    pub status_error_fg: Srgb,
    pub status_info: Srgb,
    pub status_info_bg: Srgb,
    pub status_info_fg: Srgb,
    pub danger_surface: Srgb,
    pub danger_surface_hover: Srgb,
    pub danger_border: Srgb,
}
