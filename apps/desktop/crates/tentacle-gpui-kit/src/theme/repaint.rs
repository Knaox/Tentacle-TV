//! LES COULEURS DU MOTEUR, telles que GPUI les peint. La peau (cinq nombres), ses palettes, ses thèmes et son
//! mélange avec un film vivent dans le moteur partagé (`tentacle_core::appearance`) ; ici, la même valeur
//! change de type, sans calcul ni arrondi. Les jetons que la peau ne repeint pas viennent du CSS
//! (`generated/tokens.rs`).
use gpui::Rgba;
use tentacle_client::appearance as rule;

use super::generated::tokens::{self, Palette};
use super::skin::Skin;

#[inline]
pub(super) fn paint(color: rule::Srgb) -> Rgba {
    let rule::Srgb { r, g, b, a } = color;
    Rgba { r, g, b, a }
}

#[inline]
pub(super) fn plain(color: Rgba) -> rule::Srgb {
    let Rgba { r, g, b, a } = color;
    rule::Srgb { r, g, b, a }
}

/// Chaque rôle du moteur, nommé une fois : un rôle qui s'y ajoute et qu'on oublie ici ne compile pas.
macro_rules! repainted {
    ($palette:expr, $tokens:expr, $($role:ident),+ $(,)?) => {{
        let rule::Palette { $($role),+ } = $palette;
        Palette { $($role: paint($role),)+ ..$tokens }
    }};
}

#[rustfmt::skip]
fn repaint(palette: rule::Palette, tokens: Palette) -> Palette {
    repainted!(
        palette, tokens,
        surface_0, surface_0_tint, surface_1, surface_2, surface_3, surface_4,
        surface_overlay, surface_modal, surface_sheet, surface_dropdown, surface_toolbar,
        glass_tint, glass_tint_strong, glass_panel, glass_backdrop,
        text_primary, text_secondary, text_tertiary, text_quaternary, text_disabled,
        accent, accent_soft, on_accent,
        cta_primary_bg, cta_primary_bg_hover, cta_primary_fg,
        cta_secondary_bg, cta_secondary_bg_hover, cta_secondary_fg, cta_ghost_bg, cta_ghost_bg_hover,
        gauge_track, border_subtle, border_strong, border_focus,
        fill_faint, fill_subtle, fill_soft, fill_medium, fill_strong, fill_shimmer,
        brand, brand_light, brand_dark, brand_soft, brand_glow,
        brand_accent, brand_accent_light, brand_accent_dark, brand_mid, brand_mid_deep,
        brand_accent_deep, brand_deep, brand_accent_shadow,
        status_success, status_success_bg, status_success_fg,
        status_warning, status_warning_bg, status_warning_fg,
        status_error, status_error_bg, status_error_fg,
        status_info, status_info_bg, status_info_fg,
        danger_surface, danger_surface_hover, danger_border,
    )
}

/// Les palettes d'une peau, prêtes pour GPUI.
pub trait SkinPalettes {
    fn dark(&self) -> Palette;
    fn light(&self) -> Palette;
}

impl SkinPalettes for Skin {
    fn dark(&self) -> Palette {
        repaint(self.palette(false), tokens::DARK)
    }

    fn light(&self) -> Palette {
        repaint(self.palette(true), tokens::LIGHT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ce que le moteur dit d'une image et ce que le CSS en dit : une seule valeur.
    #[test]
    fn the_engine_and_the_tokens_agree_on_what_lies_on_a_picture() {
        let of = |light| rule::Material::of(Skin::BRAND, &Skin::BRAND.palette(light), light);
        // L'étoile d'une image est celle du sombre ; en clair, le téléphone a la sienne sur la page.
        assert_eq!(paint(of(false).star), crate::cards::markers::STAR);
        for (material, tokens) in [(of(false), tokens::DARK), (of(true), tokens::LIGHT)] {
            assert_eq!(paint(material.on_media), tokens.on_media_primary);
            assert_eq!(paint(material.on_media_secondary), tokens.on_media_secondary);
            assert_eq!(paint(material.on_media_muted), tokens.on_media_muted);
        }
    }
}
