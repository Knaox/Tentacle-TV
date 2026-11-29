//! Les COULEURS des boutons (`.btn`, `.icon-btn` de `buttons.css`) : l'habit de chaque variante, et
//! le désactivé composé (GPUI n'a pas d'opacité de groupe). Sorti de `button.rs` (300 lignes au plus).
use gpui::Rgba;

use super::button::ButtonVariant;
use crate::theme;

/// Fond et encre d'un habit : (repos, survol, encre).
pub(super) fn colors(variant: ButtonVariant) -> (Option<Rgba>, Option<Rgba>, Rgba) {
    let p = theme::palette();
    let ink = Rgba {
        r: 0.043,
        g: 0.043,
        b: 0.047,
        a: 0.58,
    };
    match variant {
        ButtonVariant::Play => (None, None, p.cta_brand_fg),
        ButtonVariant::Solid => (Some(p.cta_primary_bg), Some(p.cta_primary_bg_hover), p.cta_primary_fg),
        ButtonVariant::Soft => (Some(p.fill_soft), Some(p.fill_strong), p.text_primary),
        ButtonVariant::OnMedia => (Some(ink), Some(Rgba { a: 0.74, ..ink }), p.on_media_primary),
        ButtonVariant::Ghost => (None, Some(p.fill_soft), p.text_secondary),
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
