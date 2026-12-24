//! Les lumières du fond, leur part PURE : deux grandes taches (`body::before` de la maquette), la
//! couleur en un point, la texture.
use gpui::Rgba;

use crate::theme::oklch::oklch;
use crate::theme::{FilmMode, Skin, ThemeMode};

/// La grille de la texture. Elle est étirée par la carte graphique : assez fine pour que le tramage
/// ne se lise pas, assez petite pour se calculer en deux ou trois millisecondes hors de l'interface.
pub(super) const COLUMNS: u32 = 360;
pub(super) const ROWS: u32 = 225;

/// Une lumière : sa couleur, et son opacité au centre (en millièmes : une clé de cache).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Light {
    pub rgb: [u8; 3],
    pub alpha: u16,
}

/// Une tache : `radial-gradient(<rx> <ry> at <cx> <cy>, couleur, transparent <end>)`, en parts de la boîte.
struct Spot {
    center: (f32, f32),
    radius: (f32, f32),
    end: f32,
}

/// En haut à droite, la lumière du film ; en bas à gauche, celle du thème : le bord de la page se
/// souvient de la colonne. La première est peinte DESSUS.
const SPOTS: [Spot; 2] = [
    Spot {
        center: (0.92, -0.08),
        radius: (0.70, 0.80),
        end: 0.72,
    },
    Spot {
        center: (0.0, 0.78),
        radius: (0.46, 0.88),
        end: 0.76,
    },
];

/// Les deux lumières d'une page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Lights(pub [Light; 2]);

fn light(l: f32, chroma: f32, hue: f32, alpha: f32) -> Light {
    let Rgba { r, g, b, .. } = oklch(l, chroma, hue, 1.0);
    Light {
        rgb: [r, g, b].map(|v| (v * 255.0).round() as u8),
        alpha: (alpha * 1000.0).round() as u16,
    }
}

impl Lights {
    /// Celles du thème, et du film à l'écran s'il y en a un.
    pub fn of(theme: Skin, film: Option<Skin>, how: FilmMode, mode: ThemeMode) -> Self {
        // Un fond clair ne porte qu'une demi-lumière.
        let share = if mode == ThemeMode::Light { 0.5 } else { 1.0 };
        let film = film.filter(|_| how != FilmMode::Keep);
        let scene = film.unwrap_or(theme);
        let (far, near) = match (film, how) {
            (None, _) => (0.275, 0.26),
            (Some(_), FilmMode::Take) => (0.5, 0.26),
            // En clair, un texte sombre doit encore se lire sur le bord : il s'éclaire moins.
            (Some(_), _) => (0.5, if mode == ThemeMode::Light { 0.36 } else { 0.62 }),
        };
        let edge = if how == FilmMode::Take { scene } else { theme };
        Self([
            light(0.5, (scene.chroma * 2.1).min(0.15), scene.hue, far * share),
            light(0.42, (edge.chroma * 2.4).min(0.2), edge.hue, near * share),
        ])
    }
}

/// La couleur en un point de la boîte (parts 0 → 1) : composantes 0 → 255 et opacité 0 → 1. PUR.
pub fn color_at(lights: Lights, x: f32, y: f32) -> ([f32; 3], f32) {
    let reach = |spot: &Spot| {
        let (dx, dy) = ((x - spot.center.0) / spot.radius.0, (y - spot.center.1) / spot.radius.1);
        (1.0 - (dx * dx + dy * dy).sqrt() / spot.end).max(0.0)
    };
    let [top, below] = std::array::from_fn(|i| {
        let Light { rgb, alpha } = lights.0[i];
        (rgb.map(f32::from), f32::from(alpha) / 1000.0 * reach(&SPOTS[i]))
    });
    let alpha = top.1 + below.1 * (1.0 - top.1);
    if alpha <= 0.0 {
        return (top.0, 0.0);
    }
    let rgb = std::array::from_fn(|c| (top.0[c] * top.1 + below.0[c] * below.1 * (1.0 - top.1)) / alpha);
    (rgb, alpha)
}

/// Un bruit FIXE par texel (−0,5 → 0,5) : le tramage qui casse les paliers d'un dégradé aussi doux.
pub(super) fn dither(column: u32, row: u32) -> f32 {
    let mut hash = column
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(row.wrapping_mul(0x85EB_CA77));
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2C1B_3C6D);
    hash ^= hash >> 12;
    (hash & 0xFFFF) as f32 / 65_536.0 - 0.5
}

/// Le tramage, en pas d'opacité : un pas ne change l'écran que d'un demi-niveau environ.
const GRAIN: f32 = 2.4;

/// La texture des lumières, BGRA droits à fond TRANSPARENT, `COLUMNS` × `ROWS` : elle se pose sur
/// l'aplat de la page, qui peut changer de couleur dessous sans qu'on la recalcule.
pub(super) fn rasterize(lights: Lights) -> Vec<u8> {
    let mut out = Vec::with_capacity((COLUMNS * ROWS * 4) as usize);
    for row in 0..ROWS {
        let y = (row as f32 + 0.5) / ROWS as f32;
        for column in 0..COLUMNS {
            let x = (column as f32 + 0.5) / COLUMNS as f32;
            let ([r, g, b], alpha) = color_at(lights, x, y);
            let grain = if alpha > 0.0 { dither(column, row) * GRAIN } else { 0.0 };
            let byte = |v: f32| v.round().clamp(0.0, 255.0) as u8;
            out.extend_from_slice(&[byte(b), byte(g), byte(r), byte(alpha * 255.0 + grain)]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::oklch::{contrast, over};
    use crate::theme::themes;

    const FILM: Skin = Skin::new(208.0, 0.062, 32.0, 0.165, 0.72);

    #[test]
    fn the_film_lights_the_page_and_the_theme_keeps_the_edge() {
        let blend = Lights::of(Skin::BRAND, Some(FILM), FilmMode::Blend, ThemeMode::Dark);
        let rest = Lights::of(Skin::BRAND, None, FilmMode::Blend, ThemeMode::Dark);
        // En haut à droite : le bleu du film, plus fort que la lumière du thème au repos.
        let ([r, _, b], alpha) = color_at(blend, 0.95, 0.02);
        assert!(b > r && alpha > color_at(rest, 0.95, 0.02).1);
        // En bas à gauche : la même teinte qu'au repos, celle du thème.
        assert_eq!(blend.0[1].rgb, rest.0[1].rgb);
        // Garder mon thème : le film n'éclaire rien.
        assert_eq!(
            Lights::of(Skin::BRAND, Some(FILM), FilmMode::Keep, ThemeMode::Dark).0[0],
            rest.0[0]
        );
    }

    #[test]
    fn the_middle_of_the_page_is_dark() {
        let lights = Lights::of(Skin::BRAND, Some(FILM), FilmMode::Blend, ThemeMode::Dark);
        assert_eq!(color_at(lights, 0.5, 0.95).1, 0.0);
        assert_eq!(rasterize(lights).len(), (COLUMNS * ROWS * 4) as usize);
    }

    /// Un texte posé en pleine lumière s'y lit encore, quel que soit le thème.
    #[test]
    fn a_text_reads_in_the_light() {
        for theme in &themes::READY {
            for film in themes::READY.iter().map(|other| Some(other.skin)).chain([None]) {
                for (mode, skin) in [ThemeMode::Dark, ThemeMode::Light].map(|m| (m, film.unwrap_or(theme.skin.quiet())))
                {
                    let p = if mode == ThemeMode::Light {
                        skin.light()
                    } else {
                        skin.dark()
                    };
                    let lights = Lights::of(theme.skin, film, FilmMode::Blend, mode);
                    for (x, y) in [(0.92, 0.02), (0.6, 0.1), (0.2, 0.78), (0.0, 0.79)] {
                        let (rgb, a) = color_at(lights, x, y);
                        let [r, g, b] = rgb.map(|v| v / 255.0);
                        let ground = over(Rgba { r, g, b, a }, p.surface_0);
                        assert!(
                            contrast(p.text_tertiary, ground) >= 4.5,
                            "{} {mode:?} {x} {y}",
                            theme.id
                        );
                    }
                }
            }
        }
    }
}
