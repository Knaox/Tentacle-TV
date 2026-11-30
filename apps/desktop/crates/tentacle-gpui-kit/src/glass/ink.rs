//! Les ENCRES du contenu posé sur le verre — `theme/glass/surfaceTokens.css` et
//! `components/ui/glass/lgMenu.css` de la référence, sous `:root[data-liquid-glass="native"]`.
//! Le ton est celui du thème (sombre : glyphes clairs) ; sous une SURFACE, la coquille remplace les
//! encres des glyphes par celles du ton MESURÉ (`data-lg-tone`, `shell/src/glass/tone.rs`).
use gpui::{Background, BoxShadow, Rgba, linear_color_stop, linear_gradient, point, px};

use crate::theme::{self, ThemeMode};

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Rgba {
    Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a,
    }
}

fn dark() -> bool {
    theme::mode() == ThemeMode::Dark
}

/// `--lg-row-highlight` : la pastille NEUTRE d'une rangée survolée.
pub fn row_highlight() -> Rgba {
    row_highlight_on(dark())
}

/// La même, pour un verre de ce ton (`dark` : sombre quel que soit le thème, comme les menus du
/// lecteur — `GlassSpec::dark`).
pub fn row_highlight_on(dark: bool) -> Rgba {
    if dark {
        rgba(255, 255, 255, 0.14)
    } else {
        rgba(0, 0, 0, 0.09)
    }
}

/// `--lgm-current` : la page COURANTE dans un menu de navigation (remplissage neutre).
pub fn row_current() -> Rgba {
    if dark() {
        rgba(255, 255, 255, 0.1)
    } else {
        rgba(0, 0, 0, 0.07)
    }
}

/// `--lgm-danger-highlight` : la pastille rouge PLEINE d'une destruction survolée (glyphes blancs).
pub fn danger_highlight() -> Rgba {
    rgba(220, 38, 38, 1.0)
}

/// `--lgc-scrim` (`--lg-scrim`) : le voile d'une palette posée sur la page, verre allumé (`.lg-scrim`
/// de `lgOverlays.css`) — plus léger que le voile sans verre : le verre dépoli fait le reste.
pub fn scrim() -> Rgba {
    if dark() {
        theme::glass::DARK.lg_scrim
    } else {
        theme::glass::LIGHT.lg_scrim
    }
}

/// `--lg-separator` : le filet d'un menu.
pub fn separator() -> Rgba {
    separator_on(dark())
}

/// Le filet d'un menu posé sur un verre de ce ton.
pub fn separator_on(dark: bool) -> Rgba {
    if dark {
        rgba(255, 255, 255, 0.12)
    } else {
        rgba(0, 0, 0, 0.1)
    }
}

/// `--lg-section-label` : un intertitre (`--lg-surface-glyph-on-*-secondary`).
pub fn section_label() -> Rgba {
    section_label_on(dark())
}

/// L'intertitre d'un menu posé sur un verre de ce ton (le lecteur : `section_label_on(true)`).
pub fn section_label_on(dark: bool) -> Rgba {
    if dark {
        rgba(255, 255, 255, 0.8)
    } else {
        rgba(12, 12, 18, 0.72)
    }
}

/// La MATIÈRE du verre natif quand la surface n'en demande pas, d'après le thème. Le verre
/// « regular » d'Apple bascule seul au sombre sur un dessous sombre (vu au banc : la capsule de
/// gauche, sur le haut d'une bannière, mesurée 109 contre 204 dans la référence) ; la référence garde
/// le ton du THÈME (`--lg-pane-fill` : blanc en clair, encre légère en sombre). Clair : `Clear`
/// teinté de blanc à 0,6 (mesuré 177-241, lisible partout) ; sombre : `Regular` teinté d'encre à
/// 0,30 (0,50 pour un verre sombre dans le thème clair). Réglable au banc : `TENTACLE_GLASS_STYLE=clear|regular`, `TENTACLE_GLASS_TINT_LIGHT` /
/// `_DARK` = `r,g,b,a`. Rend (`Clear` ?, teinte).
pub fn theme_material() -> (bool, Rgba) {
    material(dark())
}

/// La matière d'un verre de ce ton (`dark` : sombre), même règle que `theme_material`.
pub fn material(dark: bool) -> (bool, Rgba) {
    let clear = match std::env::var("TENTACLE_GLASS_STYLE").as_deref() {
        Ok("clear") => true,
        Ok("regular") => false,
        _ => !dark,
    };
    (clear, default_tint(dark))
}

fn default_tint(dark: bool) -> Rgba {
    if let Some(tint) = env_tint(if dark {
        "TENTACLE_GLASS_TINT_DARK"
    } else {
        "TENTACLE_GLASS_TINT_LIGHT"
    }) {
        return tint;
    }
    match (dark, self::dark()) {
        (true, true) => rgba(10, 10, 14, 0.30),
        // Un verre SOMBRE dans une fenêtre CLAIRE (ton mesuré sur une bannière sombre) : le verre d'Apple
        // tire aussi la page claire autour et s'éclaircit (rapport panneau / bannière 1,5 à 0,30). La
        // référence y reste PLUS SOMBRE que son dessous (0,77, « Plus » sur la bannière) : 0,50 (0,68).
        (true, false) => rgba(10, 10, 14, 0.50),
        (false, _) => light_from_theme(
            theme::palette_of(ThemeMode::Light).surface_toolbar,
            rgba(255, 255, 255, 0.6),
        ),
    }
}

/// La matière d'une SURFACE au ton mesuré (menu, panneau de la barre, palette, feuille, avis) :
/// celle de la référence, `--lg-surface-fill-on-{dark|light}` (`surfaceMaterial.ts`, 0,78 et 0,76,
/// prouvée lisible sur TOUT dessous) — un verre ÉPAIS, `Regular`. Le `Clear` teinté de blanc à 0,6 des
/// barres laissait passer un dessous clair : panneau d'un blanc saturé, encre faible illisible (D-30).
/// Réglable au banc : `TENTACLE_SURFACE_STYLE=clear|regular`, `TENTACLE_SURFACE_TINT_LIGHT` /
/// `_DARK` = `r,g,b,a`. Rend (`Clear` ?, teinte).
pub fn surface_material(dark: bool) -> (bool, Rgba) {
    let clear = matches!(std::env::var("TENTACLE_SURFACE_STYLE").as_deref(), Ok("clear"));
    let tint = env_tint(if dark {
        "TENTACLE_SURFACE_TINT_DARK"
    } else {
        "TENTACLE_SURFACE_TINT_LIGHT"
    })
    .unwrap_or(if dark {
        rgba(28, 28, 32, 0.78)
    } else {
        light_from_theme(
            theme::palette_of(ThemeMode::Light).surface_dropdown,
            rgba(246, 246, 248, 0.76),
        )
    });
    (clear, tint)
}

/// Les ENCRES d'une SURFACE de ce ton — `--lg-surface-glyph-on-*(-secondary)`,
/// `--lg-surface-danger-on-*` de la référence (`theme/glass/surfaceTokens.css`, `surfaceMaterial.ts` :
/// prouvées ≥ 4,5:1 sur tout dessous). Plus franches que celles d'un contrôle (`--lg-glyph-on-*`,
/// secondaire 0,74 / 0,62) que les surfaces prenaient jusqu'ici : un libellé de menu au repos (une
/// plateforme non cochée) est une encre SECONDAIRE (I-8). Rend (primaire, secondaire, danger).
pub fn surface_inks(dark: bool) -> (Rgba, Rgba, Rgba) {
    let secondary = env_alpha("TENTACLE_SURFACE_SECONDARY");
    if dark {
        (
            rgba(255, 255, 255, 0.96),
            rgba(255, 255, 255, secondary.unwrap_or(0.8)),
            rgba(255, 196, 188, 1.0),
        )
    } else {
        (
            rgba(12, 12, 18, 0.88),
            rgba(12, 12, 18, secondary.unwrap_or(0.72)),
            rgba(110, 11, 16, 1.0),
        )
    }
}

fn env_alpha(name: &str) -> Option<f32> {
    std::env::var(name).ok()?.trim().parse().ok()
}

/// La teinte CLAIRE d'un verre suit le fond clair du THÈME (D-47 : le clair du bureau adouci, plus de
/// blanc pur — un verre resté blanc s'y détachait en blanc saturé) ; un fond blanc pur garde la valeur
/// de la référence. L'opacité est toujours celle de la référence. PUR, testé.
pub fn light_from_theme(token: Rgba, reference: Rgba) -> Rgba {
    if token.r >= 0.999 && token.g >= 0.999 && token.b >= 0.999 {
        reference
    } else {
        Rgba {
            a: reference.a,
            ..token
        }
    }
}

fn env_tint(name: &str) -> Option<Rgba> {
    let raw = std::env::var(name).ok()?;
    let parts: Vec<f32> = raw.split(',').filter_map(|v| v.trim().parse().ok()).collect();
    match parts[..] {
        [r, g, b, a] => Some(rgba(r as u8, g as u8, b as u8, a)),
        _ => None,
    }
}

/// `--lg-pane-selected` : l'élément COURANT d'une barre de verre (l'onglet de la page), rose → violet.
pub fn selected_fill() -> Background {
    let (pink, violet) = if dark() {
        (rgba(236, 72, 153, 0.18), rgba(124, 58, 237, 0.1))
    } else {
        (rgba(219, 39, 119, 0.12), rgba(124, 58, 237, 0.07))
    };
    linear_gradient(140.0, linear_color_stop(pink, 0.0), linear_color_stop(violet, 1.0))
}

/// `--lg-pane-selected-shadow` : son reflet d'un demi-point en haut.
pub fn selected_shadow() -> BoxShadow {
    BoxShadow {
        color: rgba(255, 255, 255, if dark() { 0.16 } else { 0.5 }).into(),
        offset: point(px(0.0), px(0.5)),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: true,
    }
}

/// Une encre FAIBLE (secondaire, tertiaire, quaternaire) posée sur une barre de verre : verre
/// allumé, elle monte à `--lg-frost-glyph-secondary` (prouvée à 4,5:1 sur tout dessous —
/// `windowGlassNav.css`) ; sinon elle reste elle-même.
pub fn on_bar(color: Rgba) -> Rgba {
    let p = theme::palette();
    if !super::enabled() || ![p.text_secondary, p.text_tertiary, p.text_quaternary].contains(&color) {
        return color;
    }
    frost_glyph_secondary()
}

/// `--lg-frost-glyph-secondary` du thème (`paneTokens.css`) : l'encre faible d'un verre givré.
pub fn frost_glyph_secondary() -> Rgba {
    if dark() {
        rgba(255, 255, 255, 0.82)
    } else {
        rgba(12, 12, 18, 0.72)
    }
}

/// `--lgm-radius` d'un menu en liste : rayon du panneau (16) moins la marge de rangée (5).
pub const MENU_ROW_RADIUS: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// D-30 : une surface au ton mesuré prend le verre ÉPAIS de la référence (`surfaceMaterial.ts`),
    /// jamais le `Clear` teinté de blanc des barres.
    #[test]
    fn surface_prend_la_matiere_epaisse_de_la_reference() {
        let (clear, tint) = surface_material(false);
        assert!(!clear);
        assert_eq!(tint.a, 0.76);
        let (clear, tint) = surface_material(true);
        assert!(!clear);
        assert_eq!(tint, rgba(28, 28, 32, 0.78));
        // La barre, elle, garde sa matière (`Clear` teinté de blanc en clair).
        assert!(material(false).0);
    }

    /// D-47 : le verre clair suit un thème clair adouci ; un thème blanc pur garde la référence.
    #[test]
    fn teinte_claire_suit_le_theme_adouci() {
        let reference = rgba(246, 246, 248, 0.76);
        assert_eq!(light_from_theme(rgba(255, 255, 255, 1.0), reference), reference);
        assert_eq!(
            light_from_theme(rgba(243, 241, 237, 0.9), reference),
            rgba(243, 241, 237, 0.76)
        );
    }
}
