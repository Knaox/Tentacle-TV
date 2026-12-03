//! Le CADRE et le MOUVEMENT de la fenêtre PiP — règles pures, sans fenêtre ni mpv. Portage de
//! `pictureInPicture/pipGeometry.ts` (la page) et de `pip/rules/pip_{frame,motion}` (la coquille
//! CEF) : la fenêtre est la vidéo, entourée d'un LISERÉ opaque (qui recouvre les coins carrés de
//! la couche) et d'une MARGE transparente où se pose l'ombre ; elle part de l'image du lecteur et
//! rejoint son coin (280 ms), en revient plus vite (220 ms), glisse d'un cran de molette (120 ms).

use super::rules::{Box2, MIN_VIDEO_HEIGHT, MIN_VIDEO_WIDTH};

/// Le cadre autour de la vidéo, en points : la marge de l'ombre, puis le liseré.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PipFrame {
    pub shadow: f64,
    pub bezel: f64,
}

impl PipFrame {
    /// `frameFor` : macOS {4, 4} (le système tient le bord : une ombre serrée), Linux {14, 4},
    /// Windows sans cadre.
    pub fn of_platform() -> Self {
        if cfg!(target_os = "windows") {
            Self {
                shadow: 0.0,
                bezel: 0.0,
            }
        } else if cfg!(target_os = "linux") {
            Self {
                shadow: 14.0,
                bezel: 4.0,
            }
        } else {
            Self {
                shadow: 4.0,
                bezel: 4.0,
            }
        }
    }

    pub fn inset(&self) -> f64 {
        self.shadow + self.bezel
    }

    /// `pipFrameRadii` : le plus grand arrondi dont le liseré recouvre encore la pointe du coin
    /// carré de la vidéo (flèche d'un quart de cercle : `r (1 - 1/√2)`), 16 au plus.
    pub fn radii(&self) -> (f64, f64) {
        let outer = (self.bezel / (1.0 - std::f64::consts::FRAC_1_SQRT_2)).floor().min(16.0);
        (outer, (outer - self.bezel).max(0.0))
    }

    /// `windowAround` : la fenêtre dont la vidéo occupe exactement `picture`.
    pub fn window_around(&self, picture: &Box2) -> Box2 {
        let inset = self.inset();
        Box2 {
            x: picture.x - inset,
            y: picture.y - inset,
            width: picture.width + 2.0 * inset,
            height: picture.height + 2.0 * inset,
        }
    }
}

/// Réduire : l'image entre dans son coin.
pub const SHRINK_MS: f64 = 280.0;
/// Agrandir : plus court — on attend le lecteur, pas le geste.
pub const GROW_MS: f64 = 220.0;
/// Un cran de molette : la taille glisse sans traîner derrière la main.
pub const RESIZE_MS: f64 = 120.0;
/// Un pas d'animation n'avance jamais de plus de deux images à 60 Hz.
pub const MAX_STEP_MS: f64 = 34.0;
/// Un cran de molette de souris (~100 points de défilement) : 10 %.
const WHEEL_STEP: f64 = 1.1;

/// Décélération franche — l'image « se pose » (ease-out cubique).
pub fn ease_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Le rectangle à l'avancement `t` (0 → 1), au point près.
pub fn interpolate(from: &Box2, to: &Box2, t: f64) -> Box2 {
    let lerp = |a: f64, b: f64| (a + (b - a) * t).round();
    Box2 {
        x: lerp(from.x, to.x),
        y: lerp(from.y, to.y),
        width: lerp(from.width, to.width),
        height: lerp(from.height, to.height),
    }
}

/// L'image dans la zone du lecteur, au ratio `aspect` : ce que mpv y montre, bandes noires
/// exclues (centrée, comme `keepaspect`). Un ratio illisible vaut 16:9.
pub fn picture_in(area: &Box2, aspect: f64) -> Box2 {
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        16.0 / 9.0
    };
    let (mut width, mut height) = (area.width, area.width / aspect);
    if height > area.height {
        height = area.height;
        width = height * aspect;
    }
    Box2 {
        x: area.x + (area.width - width) / 2.0,
        y: area.y + (area.height - height) / 2.0,
        width,
        height,
    }
}

/// `pipWheelFactor` : le facteur de taille d'un défilement, PROPORTIONNEL (un cran de souris
/// vaut 10 %, un pavé tactile agrandit d'un mouvement continu) ; un pincement trois fois plus vite.
pub fn wheel_factor(delta_y: f64, pinch: bool) -> f64 {
    let rate = (WHEEL_STEP.ln() / 100.0) * if pinch { 3.0 } else { 1.0 };
    (-delta_y * rate).exp().clamp(1.0 / WHEEL_STEP, WHEEL_STEP)
}

/// Un défilement compté en LIGNES (`deltaMode` 1 de la référence, `LINE_PX`), en points : un cran
/// de souris arrive ainsi (3 lignes sous Linux et Windows : 120 points, les 10 % d'un cran).
pub fn wheel_lines(lines: f64) -> f64 {
    lines * 40.0
}

/// `initialPipSize` (sans largeur retenue) : flottant, le quart de l'écran entre 320 et 640 ;
/// ancré, 28 % de la fenêtre, 320 au moins — borné par le mode (60 % de l'écran, 45 % de la fenêtre).
pub fn initial_width(docked: bool, screen_width: f64, window_width: f64) -> f64 {
    if docked {
        (window_width * 0.28).max(320.0)
    } else {
        (screen_width * 0.25).clamp(320.0, 640.0)
    }
}

/// La plus petite vidéo où les boutons tiennent encore.
pub fn min_video() -> (f64, f64) {
    (MIN_VIDEO_WIDTH, MIN_VIDEO_HEIGHT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mac_frame_rounds_its_corners_to_what_the_bezel_covers() {
        let frame = PipFrame::of_platform();
        if cfg!(target_os = "macos") {
            assert_eq!((frame.shadow, frame.bezel), (4.0, 4.0));
            // 4 / (1 - 1/√2) = 13,65 → 13 dehors, 9 dedans (comme `pipFrameRadii`).
            assert_eq!(frame.radii(), (13.0, 9.0));
        }
        let around = frame.window_around(&Box2 {
            x: 100.0,
            y: 50.0,
            width: 400.0,
            height: 225.0,
        });
        assert_eq!(around.width, 400.0 + 2.0 * frame.inset());
        assert_eq!(around.x, 100.0 - frame.inset());
    }

    #[test]
    fn the_picture_sits_in_the_player_without_its_black_bands() {
        let area = Box2 {
            x: 0.0,
            y: 38.0,
            width: 1440.0,
            height: 862.0,
        };
        let picture = picture_in(&area, 16.0 / 9.0);
        assert_eq!((picture.width, picture.height), (1440.0, 810.0));
        assert!((picture.y - (38.0 + 26.0)).abs() < 0.01);
        let cinema = picture_in(&area, 2.39);
        assert!((cinema.height - 1440.0 / 2.39).abs() < 0.01);
    }

    #[test]
    fn the_motion_lands_exactly_and_decelerates() {
        let (a, b) = (
            Box2 {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            },
            Box2 {
                x: 200.0,
                y: 100.0,
                width: 300.0,
                height: 150.0,
            },
        );
        assert_eq!(interpolate(&a, &b, ease_out_cubic(1.0)), b);
        assert_eq!(interpolate(&a, &b, ease_out_cubic(0.0)), a);
        // À mi-temps, plus de 80 % du chemin est fait (ease-out cubique : 0,875).
        assert_eq!(ease_out_cubic(0.5), 0.875);
    }

    #[test]
    fn a_wheel_notch_is_ten_percent_and_never_more() {
        assert!((wheel_factor(-100.0, false) - 1.1).abs() < 1e-9);
        assert!((wheel_factor(100.0, false) - 1.0 / 1.1).abs() < 1e-9);
        assert_eq!(wheel_factor(-10_000.0, false), 1.1);
        assert!(wheel_factor(-10.0, true) > wheel_factor(-10.0, false));
        // Un cran de souris vu par GPUI (3 lignes vers le haut) : les 10 % entiers, pas 6.
        assert_eq!(wheel_factor(-wheel_lines(3.0), false), 1.1);
        assert!((wheel_factor(-wheel_lines(-3.0), false) - 1.0 / 1.1).abs() < 1e-9);
        assert!((wheel_factor(-wheel_lines(1.0), false) - 1.1_f64.powf(0.4)).abs() < 1e-9);
    }

    #[test]
    fn the_first_size_follows_the_mode() {
        assert_eq!(initial_width(false, 1512.0, 1440.0), 378.0);
        assert_eq!(initial_width(false, 3000.0, 1440.0), 640.0);
        assert_eq!(initial_width(true, 1512.0, 1000.0), 320.0);
        assert_eq!(initial_width(true, 1512.0, 1440.0), 1440.0 * 0.28);
    }
}
