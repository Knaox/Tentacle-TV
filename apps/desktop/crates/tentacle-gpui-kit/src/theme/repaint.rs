//! Les PALETTES d'une peau, sombre et claire : les jetons du thème généré (`generated/tokens.rs`),
//! repeints par ses cinq nombres. Les clartés sont celles de la maquette (`app.css`), écartées
//! d'un cheveu là où un texte serait passé sous 4,5:1 (`contrast_tests.rs`). PUR.
use gpui::Rgba;

use super::generated::tokens::{self, Palette};
use super::oklch::{READABLE, contrast, oklch, over};
use super::skin::Skin;

/// `--soft` : l'opacité de la couleur vive derrière une étiquette (sombre, clair).
const SOFT: [f32; 2] = [0.17, 0.14];

fn fade(color: Rgba, a: f32) -> Rgba {
    Rgba { a, ..color }
}

/// Les couleurs d'état (`.tag.ok`, `.warn`, `.bad`) : indépendantes de la peau.
struct States {
    success: [Rgba; 2],
    warning: [Rgba; 2],
    error: [Rgba; 2],
    info: [Rgba; 2],
}

impl States {
    /// `[le fond, le texte]` de chaque état.
    fn of(light: bool) -> Self {
        let tone = |ground: [f32; 3], a: f32, dark: [f32; 3], pale: [f32; 3]| {
            let ink = if light { pale } else { dark };
            [
                oklch(ground[0], ground[1], ground[2], a),
                oklch(ink[0], ink[1], ink[2], 1.0),
            ]
        };
        Self {
            success: tone([0.75, 0.14, 160.0], 0.18, [0.82, 0.13, 160.0], [0.4, 0.11, 160.0]),
            warning: tone([0.8, 0.14, 80.0], 0.18, [0.86, 0.12, 85.0], [0.42, 0.11, 70.0]),
            error: tone([0.68, 0.19, 25.0], 0.2, [0.8, 0.12, 25.0], [0.44, 0.17, 25.0]),
            info: tone([0.7, 0.13, 250.0], 0.18, [0.82, 0.09, 250.0], [0.42, 0.13, 255.0]),
        }
    }

    fn onto(self, palette: Palette) -> Palette {
        Palette {
            status_success: self.success[1],
            status_success_bg: self.success[0],
            status_success_fg: self.success[1],
            status_warning: self.warning[1],
            status_warning_bg: self.warning[0],
            status_warning_fg: self.warning[1],
            status_error: self.error[1],
            status_error_bg: self.error[0],
            status_error_fg: self.error[1],
            status_info: self.info[1],
            status_info_bg: self.info[0],
            status_info_fg: self.info[1],
            danger_surface: fade(self.error[0], 0.14),
            danger_surface_hover: fade(self.error[0], 0.24),
            danger_border: fade(self.error[0], 0.3),
            ..palette
        }
    }
}

impl Skin {
    fn ground(&self, light: f32, share: f32) -> Rgba {
        oklch(light, self.chroma * share, self.hue, 1.0)
    }

    /// Une encre : à peine teintée, et neutre quand le fond l'est.
    fn text(&self, light: f32, chroma: f32) -> Rgba {
        oklch(light, chroma.min(self.chroma), self.hue, 1.0)
    }

    /// La couleur vive telle qu'elle se pose sur la page (`--key`) : à sa clarté, ou un cran plus loin
    /// du fond si elle s'y lisait mal, étiquettes comprises (un magenta à 0,67 tombait à 3,9:1).
    pub fn key(&self, light: bool) -> Rgba {
        let ground = if light {
            self.ground(0.925, 0.42)
        } else {
            self.ground(0.248, 1.0)
        };
        let (mut at, step) = if light {
            ((self.key_light - 0.2).min(0.49), -0.01)
        } else {
            (self.key_light, 0.01)
        };
        loop {
            let key = oklch(at, self.key_chroma, self.key_hue, 1.0);
            let label = over(fade(key, SOFT[usize::from(light)]), ground);
            if contrast(key, label) >= READABLE || !(0.3..0.95).contains(&at) {
                return key;
            }
            at += step;
        }
    }

    /// Le violet et le rose des jetons `--brand-*`, à la teinte de cette peau.
    fn brand(&self, palette: Palette, light: bool) -> Palette {
        let down = if light { 0.06 } else { 0.0 };
        let base = |l: f32, share: f32| oklch(l - down, (self.chroma * share).min(0.22), self.hue, 1.0);
        let vivid = |l: f32, share: f32| oklch(l - down, (self.key_chroma * share).min(0.21), self.key_hue, 1.0);
        let middle = |a: Rgba, b: Rgba| Rgba {
            r: (a.r + b.r) / 2.0,
            g: (a.g + b.g) / 2.0,
            b: (a.b + b.b) / 2.0,
            a: 1.0,
        };
        let (brand, accent) = (base(0.606, 3.2), vivid(0.656, 1.35));
        Palette {
            brand,
            brand_light: base(0.72, 2.4),
            brand_dark: base(0.541, 3.6),
            brand_soft: fade(brand, 0.15),
            brand_glow: fade(brand, if light { 0.25 } else { 0.4 }),
            brand_accent: accent,
            brand_accent_light: vivid(0.74, 1.1),
            brand_accent_dark: vivid(0.592, 1.35),
            brand_mid: middle(brand, accent),
            brand_mid_deep: middle(base(0.541, 3.6), accent),
            brand_accent_deep: vivid(0.48, 1.2),
            brand_deep: base(0.4, 3.0),
            brand_accent_shadow: vivid(0.42, 1.1),
            ..palette
        }
    }

    /// La palette sombre.
    pub fn dark(&self) -> Palette {
        let veil = |a: f32| oklch(0.94, 0.03f32.min(self.chroma), self.hue, a);
        let (page, raised, float) = (
            self.ground(0.188, 0.98),
            self.ground(0.228, 1.02),
            self.ground(0.276, 1.05),
        );
        let (ink, key) = (self.text(0.975, 0.012), self.key(false));
        let on_key = oklch(0.2, 0.05f32.min(self.key_chroma), self.key_hue, 1.0);
        let palette = Palette {
            surface_0: page,
            surface_0_tint: self.ground(0.2, 1.0),
            surface_1: raised,
            surface_2: float,
            surface_3: self.ground(0.33, 1.1),
            surface_4: self.ground(0.355, 1.1),
            surface_overlay: self.ground_faded(0.1, 0.62),
            surface_modal: raised,
            surface_sheet: raised,
            surface_dropdown: self.ground(0.248, 1.0),
            surface_toolbar: fade(raised, 0.9),
            glass_tint: fade(raised, 0.72),
            glass_tint_strong: fade(self.ground(0.21, 0.9), 0.86),
            glass_panel: raised,
            glass_backdrop: self.ground_faded(0.1, 0.62),
            text_primary: ink,
            text_secondary: self.text(0.86, 0.025),
            text_tertiary: self.text(0.755, 0.035),
            text_quaternary: self.text(0.74, 0.035),
            text_disabled: self.text(0.52, 0.035),
            accent: key,
            accent_soft: fade(key, SOFT[0]),
            on_accent: on_key,
            cta_primary_bg: ink,
            cta_primary_bg_hover: self.text(1.0, 0.0),
            cta_primary_fg: page,
            cta_secondary_bg: veil(0.15),
            cta_secondary_bg_hover: veil(0.24),
            cta_secondary_fg: ink,
            cta_ghost_bg: veil(0.075),
            cta_ghost_bg_hover: veil(0.13),
            gauge_track: veil(0.18),
            border_subtle: veil(0.12),
            border_strong: veil(0.2),
            border_focus: fade(key, 0.9),
            fill_faint: veil(0.04),
            fill_subtle: veil(0.075),
            fill_soft: veil(0.1),
            fill_medium: veil(0.15),
            fill_strong: veil(0.26),
            fill_shimmer: veil(0.08),
            ..tokens::DARK
        };
        States::of(false).onto(self.brand(palette, false))
    }

    /// La palette claire, des mêmes cinq nombres.
    pub fn light(&self) -> Palette {
        let veil = |a: f32| oklch(0.25, 0.04f32.min(self.chroma), self.hue, a);
        let (page, raised, float) = (
            self.ground(0.925, 0.42),
            self.ground(0.955, 0.3),
            self.ground(0.975, 0.2),
        );
        let (ink, key) = (self.text(0.21, 0.03), self.key(true));
        let on_key = oklch(0.985, 0.01f32.min(self.key_chroma), self.key_hue, 1.0);
        let palette = Palette {
            surface_0: page,
            surface_0_tint: self.ground(0.915, 0.44),
            surface_1: raised,
            surface_2: self.ground(0.9, 0.5),
            surface_3: self.ground(0.87, 0.6),
            surface_4: self.ground(0.85, 0.6),
            surface_overlay: self.ground_faded(0.25, 0.4),
            surface_modal: raised,
            surface_sheet: raised,
            surface_dropdown: float,
            surface_toolbar: fade(raised, 0.9),
            glass_tint: fade(float, 0.76),
            glass_tint_strong: fade(float, 0.88),
            glass_panel: float,
            glass_backdrop: self.ground_faded(0.25, 0.4),
            text_primary: ink,
            text_secondary: self.text(0.35, 0.04),
            text_tertiary: self.text(0.43, 0.045),
            text_quaternary: self.text(0.445, 0.045),
            text_disabled: self.text(0.66, 0.045),
            accent: key,
            accent_soft: fade(key, SOFT[1]),
            on_accent: on_key,
            cta_primary_bg: ink,
            cta_primary_bg_hover: self.text(0.3, 0.03),
            cta_primary_fg: page,
            cta_secondary_bg: veil(0.12),
            cta_secondary_bg_hover: veil(0.19),
            cta_secondary_fg: ink,
            cta_ghost_bg: veil(0.065),
            cta_ghost_bg_hover: veil(0.11),
            gauge_track: veil(0.16),
            border_subtle: veil(0.14),
            border_strong: veil(0.22),
            border_focus: fade(key, 0.9),
            fill_faint: veil(0.035),
            fill_subtle: veil(0.065),
            fill_soft: veil(0.09),
            fill_medium: veil(0.12),
            fill_strong: veil(0.22),
            fill_shimmer: veil(0.07),
            ..tokens::LIGHT
        };
        States::of(true).onto(self.brand(palette, true))
    }

    /// Un voile sombre à la teinte du fond.
    fn ground_faded(&self, light: f32, a: f32) -> Rgba {
        oklch(light, self.chroma * 0.6, self.hue, a)
    }
}
