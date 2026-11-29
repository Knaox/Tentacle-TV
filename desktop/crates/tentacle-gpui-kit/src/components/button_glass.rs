//! L'HABIT DE VERRE des boutons d'une page (`lg-glass-btn`, `lg-content-control` de
//! `lgPageGlass.css`) : verre ALLUMÉ, hors d'une surface (`surface_scope`), les boutons doux, de
//! danger et d'accent quittent leur aplat pour le verre neutre de la page — remplissage
//! `--lgp-fill`, anneau `--lgp-edge` (traits intérieurs), ombre `--lgp-depth`, encre `--lgp-glyph` ; le danger garde
//! son encre (`--lgp-danger`), l'accent la sienne (`--lgd-accent-fg`), jamais le fond rouge ou
//! violet de l'habit sans verre. Valeurs : `cef-0660079d1/global/jetons.{sombre,clair}-verre.json`.
//!
//! Les deux couches du remplissage sombre (`rgba(255,255,255,.05)` sur `rgba(7,5,12,.08)`) sont
//! fondues en UNE, exacte quel que soit le dessous : alpha 1 − (1 − a₁)(1 − a₂), couleur pondérée.
use gpui::{BoxShadow, Hsla, Rgba, Styled, point, px};

use super::ButtonVariant;
use crate::theme::{self, ThemeMode};

fn rgba(r: f32, g: f32, b: f32, a: f32) -> Rgba {
    Rgba {
        r: r / 255.0,
        g: g / 255.0,
        b: b / 255.0,
        a,
    }
}

/// `top` à `a_top` posé sur `under` à `a_under`, en une couche.
fn over(top: (f32, f32, f32), a_top: f32, under: (f32, f32, f32), a_under: f32) -> Rgba {
    let alpha = 1.0 - (1.0 - a_top) * (1.0 - a_under);
    let mix = |t: f32, u: f32| (t * a_top + u * a_under * (1.0 - a_top)) / alpha;
    rgba(mix(top.0, under.0), mix(top.1, under.1), mix(top.2, under.2), alpha)
}

fn applies(variant: ButtonVariant) -> bool {
    crate::glass::enabled()
        && !super::surface_scope::on_surface()
        && matches!(
            variant,
            ButtonVariant::Soft | ButtonVariant::Danger | ButtonVariant::Accent
        )
}

/// (repos, survol, encre) du verre de la page, ou `None` : l'habit ordinaire.
pub(super) fn colors(variant: ButtonVariant) -> Option<(Option<Rgba>, Option<Rgba>, Rgba)> {
    if !applies(variant) {
        return None;
    }
    let dark = theme::mode() == ThemeMode::Dark;
    let white = (255.0, 255.0, 255.0);
    let ink_base = (7.0, 5.0, 12.0);
    let (rest, hover) = if dark {
        (over(white, 0.05, ink_base, 0.08), over(white, 0.09, ink_base, 0.14))
    } else {
        (rgba(255.0, 255.0, 255.0, 0.55), rgba(255.0, 255.0, 255.0, 0.78))
    };
    let ink = match (variant, dark) {
        (ButtonVariant::Danger, true) => rgba(255.0, 196.0, 188.0, 1.0),
        (ButtonVariant::Danger, false) => rgba(110.0, 11.0, 16.0, 1.0),
        (ButtonVariant::Accent, true) => rgba(221.0, 214.0, 254.0, 1.0),
        (ButtonVariant::Accent, false) => rgba(109.0, 40.0, 217.0, 1.0),
        (_, true) => rgba(255.0, 255.0, 255.0, 0.94),
        (_, false) => rgba(12.0, 12.0, 18.0, 0.88),
    };
    Some((Some(rest), Some(hover), ink))
}

fn shadow(color: Rgba, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        color: Hsla::from(color),
        offset: point(px(0.0), px(y)),
        // CSS `blur` vaut 2σ, GPUI prend σ.
        blur_radius: px(blur / 2.0),
        spread_radius: px(spread),
        inset: false,
    }
}

/// Un trait INTÉRIEUR (`inset 0 y 0 spread couleur`).
fn edge(color: Rgba, y: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        inset: true,
        ..shadow(color, y, 0.0, spread)
    }
}

/// L'anneau (`--lgp-edge`, son trait intérieur de 1) et la profondeur (`--lgp-depth`).
pub(super) fn dress<E: Styled>(variant: ButtonVariant, button: E) -> E {
    if !applies(variant) {
        return button;
    }
    if theme::mode() == ThemeMode::Dark {
        button.shadow(vec![
            edge(rgba(255.0, 255.0, 255.0, 0.07), 0.0, 1.0),
            edge(rgba(255.0, 255.0, 255.0, 0.16), 1.0, 0.0),
            shadow(rgba(0.0, 0.0, 0.0, 0.16), 1.0, 2.0, 0.0),
            shadow(rgba(0.0, 0.0, 0.0, 0.35), 6.0, 16.0, -12.0),
        ])
    } else {
        button.shadow(vec![
            edge(rgba(255.0, 255.0, 255.0, 0.75), 0.0, 1.0),
            edge(rgba(255.0, 255.0, 255.0, 0.9), 1.0, 0.0),
            shadow(rgba(0.0, 0.0, 0.0, 0.06), 1.0, 2.0, 0.0),
            shadow(rgba(60.0, 20.0, 80.0, 0.18), 6.0, 14.0, -8.0),
        ])
    }
}
