//! Les DEUX HABITS du chat (`chat.css`, variables `--wtc-*`) : sur une page de LECTURE, une encre
//! sombre en dur, la même dans les deux thèmes (elle flotte sur la vidéo) ; partout ailleurs, les
//! jetons du thème — en thème clair le chat est clair. Opaque, sans flou, dans les deux cas.
use gpui::{BoxShadow, Rgba};
use tentacle_gpui_kit::theme::{self, hex_alpha};

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub surface: Rgba,
    pub capsule: Rgba,
    pub fg: Rgba,
    pub fg2: Rgba,
    pub fg3: Rgba,
    pub line: Rgba,
    pub fill: Rgba,
    pub fill_hover: Rgba,
    pub bubble: Rgba,
    pub bubble_self: Rgba,
    pub accent: Rgba,
    pub solid: Rgba,
    pub solid_fg: Rgba,
    pub on_video: bool,
}

impl Skin {
    pub fn new(on_video: bool) -> Self {
        if on_video {
            return Self {
                surface: hex_alpha(0x131315, 1.0),
                capsule: hex_alpha(0x18181B, 1.0),
                fg: hex_alpha(0xFFFFFF, 1.0),
                fg2: hex_alpha(0xFFFFFF, 0.74),
                fg3: hex_alpha(0xFFFFFF, 0.58),
                line: hex_alpha(0xFFFFFF, 0.1),
                fill: hex_alpha(0xFFFFFF, 0.09),
                fill_hover: hex_alpha(0xFFFFFF, 0.14),
                bubble: hex_alpha(0xFFFFFF, 0.1),
                bubble_self: hex_alpha(0xE58CF0, 0.26),
                accent: hex_alpha(0xE58CF0, 1.0),
                solid: hex_alpha(0xF4F2EE, 1.0),
                solid_fg: hex_alpha(0x131315, 1.0),
                on_video,
            };
        }
        let p = theme::palette();
        Self {
            surface: p.surface_dropdown,
            capsule: p.surface_dropdown,
            fg: p.text_primary,
            fg2: p.text_secondary,
            // 66 % de l'encre du thème (pas `--text-tertiary` : 4,2:1 en clair, sous le seuil à 12 px).
            fg3: Rgba {
                a: p.text_primary.a * 0.66,
                ..p.text_primary
            },
            line: p.border_subtle,
            fill: p.fill_soft,
            fill_hover: p.fill_medium,
            bubble: p.fill_soft,
            bubble_self: Rgba { a: 0.16, ..p.accent },
            accent: p.accent,
            solid: p.cta_primary_bg,
            solid_fg: p.cta_primary_fg,
            on_video,
        }
    }

    /// `--wtc-shadow` : sur la vidéo, un liseré et une ombre large ; ailleurs, l'ombre des menus.
    pub fn shadow(&self) -> Vec<BoxShadow> {
        if !self.on_video {
            return theme::shadow_dropdown();
        }
        vec![
            BoxShadow {
                color: hex_alpha(0xFFFFFF, 0.08).into(),
                offset: gpui::point(gpui::px(0.0), gpui::px(0.0)),
                blur_radius: gpui::px(0.0),
                spread_radius: gpui::px(1.0),
                inset: false,
            },
            BoxShadow {
                color: hex_alpha(0x000000, 0.85).into(),
                offset: gpui::point(gpui::px(0.0), gpui::px(20.0)),
                blur_radius: gpui::px(50.0),
                spread_radius: gpui::px(-14.0),
                inset: false,
            },
        ]
    }

    /// `--wtc-edge` : le liseré de la bulle.
    pub fn edge(&self) -> Vec<BoxShadow> {
        if !self.on_video {
            return theme::shadow_dropdown();
        }
        vec![BoxShadow {
            color: hex_alpha(0xFFFFFF, 0.08).into(),
            offset: gpui::point(gpui::px(0.0), gpui::px(0.0)),
            blur_radius: gpui::px(0.0),
            spread_radius: gpui::px(1.0),
            inset: false,
        }]
    }
}
