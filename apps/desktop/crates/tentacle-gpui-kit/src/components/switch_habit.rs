//! L'HABIT de l'interrupteur : sans verre, `.ctl-switch` de `theme/controls.css` (piste
//! `--fill-strong`, allumé `--accent`, pouce blanc et son ombre `0 1px 3px` à 0,45) ; verre ALLUMÉ,
//! `lgControls.css` et `lgPageGlass.css` (piste en creux `--lgp-track`, allumé à l'accent UNI
//! `--lgd-accent` — violet, jamais le rose de marque —, pouce en lentille `--lgc-knob` cerclé de
//! `--lgc-edge-strong` et posé par `--lg-shadow-contact`, la piste creusée par `--lgp-track-edge`). Valeurs relevées dans
//! `cef-0660079d1/global/jetons.{sombre,clair}-verre.json`.
use gpui::{BoxShadow, Hsla, Rgba, point, px};

use crate::theme::{self, ThemeMode, hex, hex_alpha};

pub(super) struct Habit {
    pub track: Rgba,
    pub on: Rgba,
    /// Le pouce : haut et bas de son dégradé (un aplat sans verre).
    pub knob: (Rgba, Rgba),
    /// L'ombre du pouce, et verre allumé ses traits intérieurs (`--lgc-edge-strong`).
    pub knob_shadow: Vec<BoxShadow>,
    /// Le creux de la piste (`--lgp-track-edge`) ; sans verre, aucun.
    pub track_shadow: Vec<BoxShadow>,
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Rgba {
    Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a,
    }
}

fn shadow(color: Rgba, y: f32, blur: f32) -> BoxShadow {
    BoxShadow {
        color: Hsla::from(color),
        offset: point(px(0.0), px(y)),
        // CSS `blur` vaut 2σ, GPUI prend σ.
        blur_radius: px(blur / 2.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

/// Un trait INTÉRIEUR (`inset 0 y blur spread couleur`).
fn edge(color: Rgba, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        inset: true,
        blur_radius: px(blur / 2.0),
        spread_radius: px(spread),
        ..shadow(color, y, 0.0)
    }
}

pub(super) fn habit() -> Habit {
    let p = theme::palette();
    if !crate::glass::enabled() {
        return Habit {
            track: p.fill_strong,
            on: p.accent,
            knob: (hex(0xFFFFFF), hex(0xFFFFFF)),
            knob_shadow: vec![BoxShadow {
                color: Hsla::from(hex_alpha(0, 0.45)),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(3.0),
                spread_radius: px(0.0),
                inset: false,
            }],
            track_shadow: Vec::new(),
        };
    }
    let dark = theme::mode() == ThemeMode::Dark;
    let knob = (rgba(255, 255, 255, 0.98), rgba(244, 244, 248, 0.92));
    if dark {
        Habit {
            track: rgba(255, 255, 255, 0.06),
            on: rgba(139, 92, 246, 1.0),
            knob,
            knob_shadow: vec![
                edge(rgba(0, 0, 0, 0.1), 0.0, 0.0, 1.0),
                edge(rgba(255, 255, 255, 0.22), 1.0, 0.0, 0.0),
                edge(rgba(255, 255, 255, 0.1), -1.0, 0.0, 0.0),
                shadow(rgba(0, 0, 0, 0.14), 0.5, 1.0),
            ],
            track_shadow: vec![edge(rgba(0, 0, 0, 0.3), 1.0, 1.5, -0.5)],
        }
    } else {
        Habit {
            track: rgba(0, 0, 0, 0.05),
            on: rgba(124, 58, 237, 1.0),
            knob,
            knob_shadow: vec![
                edge(rgba(11, 11, 16, 0.06), 0.0, 0.0, 1.0),
                shadow(rgba(11, 11, 16, 0.08), 0.5, 1.0),
            ],
            track_shadow: vec![edge(rgba(0, 0, 0, 0.08), 1.0, 1.5, -0.5)],
        }
    }
}
