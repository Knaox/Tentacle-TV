//! Les jetons d'Octave (`--oc-*`, `music/octave/octaveTokens.css`) : tout dérive des jetons de
//! Tentacle (`tentacle_gpui_kit::theme`) ; seules quelques valeurs sont propres à Octave (l'encre
//! des panneaux, le dock). À LIRE AU RENDU (le schéma change en direct).
//!
//! La « nuit » d'Octave (`octaveNight.css`) : le dock reste SOMBRE dans les deux thèmes — il lit
//! `night()`, les jetons du thème sombre (et son encre plus dense au-dessus d'une page claire).
//! `.octave-night` est une PORTÉE du CSS : ce qui se dessine dedans (transport, glissières, puces)
//! lit ses jetons, et les mêmes commandes posées sur la page (le lecteur « En cours ») lisent ceux
//! du thème. Ici : `in_night` ouvre la portée le temps de construire le dock, `here()` rend les
//! jetons du lieu (F-3 : sur la feuille claire, les commandes lisaient la nuit — blanc sur blanc).

use std::cell::Cell;
use std::time::Duration;

use gpui::{BoxShadow, Hsla, Pixels, Rgba, point, px};
use tentacle_gpui_kit::theme::{self, Palette, ThemeMode};

/// Les couleurs d'Octave pour un schéma.
#[derive(Clone, Copy)]
pub struct OcPalette {
    /// La palette de Tentacle dessous (texte, remplissages, bordures…).
    pub base: &'static Palette,
    /// `--oc-ink` : la page.
    pub ink: Rgba,
    /// `--oc-ink-raised` : un panneau posé sur l'encre (la file, un îlot).
    pub ink_raised: Rgba,
    /// `--oc-ink-menu` : ce qui flotte (menu, bulle).
    pub ink_menu: Rgba,
    /// `--oc-hover`, `--oc-selected`, `--oc-line`.
    pub hover: Rgba,
    pub selected: Rgba,
    pub line: Rgba,
    /// `--oc-accent` (= `--oc-accent-text`) et `--oc-accent-soft`.
    pub accent: Rgba,
    pub accent_soft: Rgba,
    /// `--oc-dock-bg`, `--oc-dock-highlight`.
    pub dock_bg: Rgba,
    pub dock_highlight: Rgba,
}

impl OcPalette {
    fn of(mode: ThemeMode, night_over: Option<ThemeMode>) -> Self {
        let base = theme::palette_of(mode);
        let light = mode == ThemeMode::Light;
        // Au-dessus d'une page CLAIRE, le verre de nuit s'épaissit (`octaveNight.css` : 0,88, sinon 0,72).
        // GPUI n'a pas de `backdrop-filter` : sans le flou de 20 px, la page se LIRAIT au travers ; l'encre
        // s'épaissit (0,94) jusqu'au verre natif (`verre`) — écart dit au rapport.
        let dock_alpha = if night_over == Some(ThemeMode::Light) {
            0.96
        } else {
            0.94
        };
        Self {
            base,
            ink: base.surface_0,
            ink_raised: if light {
                theme::hex(0xFBFAF8)
            } else {
                theme::hex(0x131315)
            },
            ink_menu: base.surface_dropdown,
            hover: base.fill_subtle,
            selected: base.fill_soft,
            line: base.border_subtle,
            accent: base.accent,
            accent_soft: base.accent_soft,
            // `rgba(19, 19, 21, .72)` en dur dans `octaveTokens.css` (`--oc-dock-bg`).
            dock_bg: theme::hex_alpha(0x131315, dock_alpha),
            dock_highlight: theme::hex_alpha(0xFFFFFF, 0.08),
        }
    }
}

/// Les jetons du schéma courant.
pub fn palette() -> OcPalette {
    OcPalette::of(theme::mode(), None)
}

/// La nuit d'Octave (le dock) : les jetons du thème SOMBRE, quel que soit le thème.
pub fn night() -> OcPalette {
    OcPalette::of(ThemeMode::Dark, Some(theme::mode()))
}

thread_local! {
    /// On construit dans la portée de la nuit (le dock).
    static IN_NIGHT: Cell<bool> = const { Cell::new(false) };
}

/// Construit `build` dans la portée de la NUIT : ce qu'il pose lit `night()` par `here()`.
pub fn in_night<R>(build: impl FnOnce() -> R) -> R {
    let before = IN_NIGHT.replace(true);
    let built = build();
    IN_NIGHT.set(before);
    built
}

/// Les jetons du LIEU où l'on dessine : la nuit dans le dock, le thème partout ailleurs. Pour ce qui
/// se pose aux deux endroits (le transport, les glissières, la qualité, la transition douce…).
pub fn here() -> OcPalette {
    if IN_NIGHT.get() { night() } else { palette() }
}

// ── Les formes (`--oc-radius-*`) ─────────────────────────────────────────────
pub const RADIUS_ART_SM: Pixels = theme::RADIUS_SM;
pub const RADIUS_ART: Pixels = theme::RADIUS_LG;
pub const RADIUS_ART_LG: Pixels = theme::RADIUS_XL;
pub const RADIUS_PANEL: Pixels = theme::RADIUS_2XL;
pub const RADIUS_DOCK: Pixels = theme::RADIUS_3XL;
/// `rounded-[10px]` des entrées du rail.
pub const RADIUS_NAV: Pixels = px(10.0);

// ── La mise en page ──────────────────────────────────────────────────────────
pub const SIDEBAR_WIDTH: Pixels = px(244.0);
pub const QUEUE_WIDTH: Pixels = px(340.0);
pub const DOCK_HEIGHT: Pixels = px(76.0);
pub const DOCK_INSET: Pixels = px(16.0);
pub const DOCK_MAX: Pixels = px(1320.0);
/// La place que le dock prend au bas de la page (`DOCK_ROOM` de `OctaveShell.tsx`).
pub const DOCK_ROOM: Pixels = px(76.0 + 16.0 * 2.0 + 16.0);
pub const RAIL_HEIGHT: Pixels = px(4.0);
pub const THUMB_SIZE: Pixels = px(12.0);

// ── Le mouvement ─────────────────────────────────────────────────────────────
pub const DURATION_SLOW: Duration = Duration::from_millis(320);

// ── Les ombres (`--oc-shadow-*`) ─────────────────────────────────────────────
fn shadow(y: f32, blur: f32, spread: f32, color: Rgba) -> BoxShadow {
    BoxShadow {
        color: Hsla::from(color),
        offset: point(px(0.0), px(y)),
        // Le CSS donne le flou en « 2σ » ; GPUI prend σ (même règle que `ShadowLayer::to_gpui`).
        blur_radius: px(blur / 2.0),
        spread_radius: px(spread),
        inset: false,
    }
}

/// `--oc-shadow-art` : sous une pochette de carte.
pub fn shadow_art() -> Vec<BoxShadow> {
    if theme::mode() == ThemeMode::Light {
        vec![shadow(10.0, 22.0, -14.0, theme::hex_alpha(0x131315, 0.3))]
    } else {
        vec![shadow(10.0, 24.0, -14.0, theme::hex_alpha(0x000000, 0.7))]
    }
}

/// `--oc-shadow-art-lg` : la pochette d'une tête de vue.
pub fn shadow_art_lg() -> Vec<BoxShadow> {
    if theme::mode() == ThemeMode::Light {
        vec![shadow(22.0, 46.0, -22.0, theme::hex_alpha(0x131315, 0.36))]
    } else {
        vec![shadow(24.0, 60.0, -20.0, theme::hex_alpha(0x000000, 0.9))]
    }
}

/// `--oc-shadow-play` : le bouton Lecture.
pub fn shadow_play() -> Vec<BoxShadow> {
    if theme::mode() == ThemeMode::Light {
        vec![shadow(6.0, 14.0, -8.0, theme::hex_alpha(0x131315, 0.35))]
    } else {
        vec![shadow(6.0, 16.0, -8.0, theme::hex_alpha(0x000000, 0.6))]
    }
}

/// L'ombre et l'arête haute du dock (`--oc-dock-shadow` + `inset 0 1px 0 --oc-dock-highlight`).
pub fn dock_shadow() -> Vec<BoxShadow> {
    let night = night();
    let mut layers = if theme::mode() == ThemeMode::Light {
        vec![
            shadow(16.0, 36.0, -18.0, theme::hex_alpha(0x131315, 0.5)),
            shadow(2.0, 8.0, 0.0, theme::hex_alpha(0x131315, 0.14)),
        ]
    } else {
        vec![shadow(18.0, 40.0, -20.0, theme::hex_alpha(0x000000, 0.9))]
    };
    layers.push(BoxShadow {
        inset: true,
        blur_radius: px(0.0),
        ..shadow(1.0, 0.0, 0.0, night.dock_highlight)
    });
    layers
}

/// `--shadow-edge` (`--oc-shadow-panel`) : l'arête d'un panneau.
pub fn shadow_panel() -> Vec<BoxShadow> {
    theme::box_shadow(theme::shadows().shadow_edge)
}

/// `--shadow-dropdown` (`--oc-shadow-menu`).
pub fn shadow_menu() -> Vec<BoxShadow> {
    theme::shadow_dropdown()
}
