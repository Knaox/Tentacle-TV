//! Les HABITS de la discussion : sur une page de LECTURE, du graphite neutre en dur, le même dans les deux
//! thèmes ; partout ailleurs, les jetons du thème et du film à l'écran. Mes bulles portent le dégradé des
//! gestes, et elles seules.
use gpui::{Background, BoxShadow, Rgba, linear_color_stop, linear_gradient, point, px};
use tentacle_gpui_kit::theme::{self, Action, hex_alpha};

/// Ce que portent MES bulles sur la vidéo : le dégradé de la maquette, du violet à la couleur du film. C'est la
/// seule couleur de la discussion dans le lecteur ; `false` les rend graphite comme les autres.
const MY_BUBBLES_KEEP_THE_GRADIENT_ON_VIDEO: bool = true;

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub surface: Rgba,
    pub capsule: Rgba,
    pub fg: Rgba,
    pub fg2: Rgba,
    pub fg3: Rgba,
    pub fill: Rgba,
    pub fill_hover: Rgba,
    pub bubble: Rgba,
    pub accent: Rgba,
    /// Le fond de mes bulles et du bouton d'envoi, et l'encre qui s'y lit.
    mine: Action,
    pub on_video: bool,
}

impl Skin {
    /// À lire HORS de `Scope::Video` : le dégradé y perdrait son violet.
    pub fn new(on_video: bool) -> Self {
        let mine = theme::action();
        if on_video {
            let graphite = Action {
                start: hex_alpha(0x4A4A50, 1.0),
                end: hex_alpha(0x4A4A50, 1.0),
                ink: hex_alpha(0xFFFFFF, 1.0),
            };
            return Self {
                surface: hex_alpha(0x141416, 0.9),
                capsule: hex_alpha(0x18181B, 0.94),
                fg: hex_alpha(0xFFFFFF, 1.0),
                fg2: hex_alpha(0xFFFFFF, 0.84),
                fg3: hex_alpha(0xFFFFFF, 0.66),
                fill: hex_alpha(0xFFFFFF, 0.14),
                fill_hover: hex_alpha(0xFFFFFF, 0.2),
                bubble: hex_alpha(0xFFFFFF, 0.15),
                accent: hex_alpha(0xFFFFFF, 0.92),
                mine: if MY_BUBBLES_KEEP_THE_GRADIENT_ON_VIDEO {
                    mine
                } else {
                    graphite
                },
                on_video,
            };
        }
        let p = theme::palette();
        Self {
            surface: p.surface_dropdown,
            capsule: p.surface_dropdown,
            fg: p.text_primary,
            fg2: p.text_secondary,
            fg3: p.text_tertiary,
            fill: p.fill_medium,
            fill_hover: p.fill_strong,
            bubble: p.fill_medium,
            accent: p.accent,
            mine,
            on_video,
        }
    }

    pub fn mine_ink(&self) -> Rgba {
        self.mine.ink
    }

    /// Le dégradé (`112deg`), d'un bout à l'autre de la bulle.
    pub fn mine_fill(&self) -> Background {
        let (from, to) = self.mine.straight();
        linear_gradient(112.0, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0))
    }

    /// L'ombre du panneau.
    pub fn shadow(&self) -> Vec<BoxShadow> {
        if !self.on_video {
            return theme::shadow_dropdown();
        }
        vec![shade(30.0, 60.0, -20.0, 0.9)]
    }

    /// Le liseré et l'ombre d'une bulle qui flotte.
    pub fn edge(&self) -> Vec<BoxShadow> {
        if !self.on_video {
            return theme::shadow_dropdown();
        }
        let rim = BoxShadow {
            color: hex_alpha(0xFFFFFF, 0.1).into(),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(1.0),
            inset: false,
        };
        vec![rim, shade(12.0, 28.0, -10.0, 0.7)]
    }
}

fn shade(y: f32, blur: f32, spread: f32, alpha: f32) -> BoxShadow {
    BoxShadow {
        color: hex_alpha(0x000000, alpha).into(),
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    }
}
