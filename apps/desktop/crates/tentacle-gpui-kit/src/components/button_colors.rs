//! Les COULEURS des boutons : l'habit de chaque variante, et le désactivé composé (GPUI n'a pas
//! d'opacité de groupe).
use gpui::Rgba;

use super::button::ButtonVariant;
use crate::theme::{self, hex, hex_alpha};

/// Fond et encre d'un habit : (repos, survol, encre).
pub(super) fn colors(variant: ButtonVariant) -> (Option<Rgba>, Option<Rgba>, Rgba) {
    let p = theme::palette();
    match variant {
        // Le dégradé se peint à part (`action_fill`).
        ButtonVariant::Play | ButtonVariant::Solid => (None, None, p.cta_brand_fg),
        ButtonVariant::Soft => (
            Some(p.cta_secondary_bg),
            Some(p.cta_secondary_bg_hover),
            p.cta_secondary_fg,
        ),
        ButtonVariant::OnMedia => {
            // À la teinte de la page ; sans flou derrière, plus dense que la maquette. En clair, un verre
            // pâle à encre sombre ; sur une vidéo, la palette est toujours sombre.
            let veil = |color: Rgba, a: f32| Some(Rgba { a, ..color });
            if theme::reads_light() {
                (veil(p.glass_tint, 0.78), veil(p.glass_tint, 0.92), p.text_primary)
            } else {
                (veil(p.surface_1, 0.66), veil(p.surface_3, 0.8), p.on_media_primary)
            }
        }
        ButtonVariant::Ghost => (None, Some(p.fill_subtle), p.text_secondary),
        ButtonVariant::White => (Some(hex(0xFFFFFF)), Some(hex(0xE4E4E8)), hex(0x131315)),
        ButtonVariant::Grey => (
            Some(hex_alpha(0xFFFFFF, 0.2)),
            Some(hex_alpha(0xFFFFFF, 0.32)),
            hex(0xFFFFFF),
        ),
        ButtonVariant::Danger => (Some(p.status_error_bg), Some(p.danger_surface_hover), p.status_error_fg),
        ButtonVariant::Accent => (Some(p.accent_soft), Some(Rgba { a: 0.26, ..p.accent }), p.accent),
    }
}

/// Le socle commun de `.btn` et `.icon-btn`. Désactivé, `opacity: .45` vaut pour le GROUPE (fond
/// puis libellé) ; GPUI l'applique à chaque tracé : on compose — fond à 45 %, encre sur `behind`.
pub(super) const DISABLED: f32 = 0.45;

pub(super) fn faded(color: Rgba) -> Rgba {
    Rgba {
        a: color.a * DISABLED,
        ..color
    }
}

pub(super) fn composed(ink: Rgba, behind: Rgba) -> Rgba {
    let mix = |ink: f32, behind: f32| ink * DISABLED + behind * (1.0 - DISABLED);
    Rgba {
        r: mix(ink.r, behind.r),
        g: mix(ink.g, behind.g),
        b: mix(ink.b, behind.b),
        a: 1.0,
    }
}

/// Fond, survol et encre d'un habit, DÉSACTIVÉ compris.
pub(super) fn dressed(variant: ButtonVariant, disabled: bool, behind: Rgba) -> (Option<Rgba>, Option<Rgba>, Rgba) {
    let (rest, hover, ink) = colors(variant);
    if disabled {
        (rest.map(faded), None, composed(ink, behind))
    } else {
        (rest, hover, ink)
    }
}
