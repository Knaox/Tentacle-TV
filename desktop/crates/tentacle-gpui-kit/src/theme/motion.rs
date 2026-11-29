//! Durées et courbes — `tokens.css` (« Motion ») et les noms de courbe CSS et
//! framer-motion. Une animation du prototype RECOPIE la durée et la courbe du
//! web : `Animation::new(theme::DURATION_CARD).with_easing(theme::ease_out_css())`.

use std::time::Duration;

const fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

// ── Paliers (`--duration-*`) ───────────────────────────────────────────────
pub const DURATION_INSTANT: Duration = ms(120);
pub const DURATION_FAST: Duration = ms(160);
pub const DURATION_BASE: Duration = ms(220);
pub const DURATION_SLOW: Duration = ms(320);
pub const DURATION_PAGE: Duration = ms(140);

// ── Par rôle ───────────────────────────────────────────────────────────────
pub const DURATION_PRESS: Duration = ms(120);
pub const DURATION_HOVER: Duration = ms(160);
pub const DURATION_MENU_IN: Duration = ms(180);
pub const DURATION_MENU_OUT: Duration = ms(120);
pub const DURATION_CARD: Duration = ms(220);
pub const DURATION_SHEET_IN: Duration = ms(320);
pub const DURATION_SHEET_OUT: Duration = ms(200);

/// `--hover-delay` : le survol prolongé d'une carte.
pub const HOVER_DELAY: Duration = ms(800);

/// Une courbe `cubic-bezier(x1, y1, x2, y2)` CSS, résolue comme le navigateur
/// (x → t par Newton, repli par dichotomie), pour `Animation::with_easing`.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 + Clone {
    move |x: f32| {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let t = solve_t(x, x1, x2);
        bezier(t, y1, y2)
    }
}

/// Une coordonnée de la courbe (points 0 et 1 fixés à 0 et 1).
fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t
}

fn bezier_slope(t: f32, p1: f32, p2: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * p1 + 6.0 * u * t * (p2 - p1) + 3.0 * t * t * (1.0 - p2)
}

fn solve_t(x: f32, x1: f32, x2: f32) -> f32 {
    let mut t = x;
    for _ in 0..8 {
        let error = bezier(t, x1, x2) - x;
        if error.abs() < 1e-6 {
            return t;
        }
        let slope = bezier_slope(t, x1, x2);
        if slope.abs() < 1e-6 {
            break;
        }
        t -= error / slope;
    }
    // Dichotomie : la pente s'annule près des extrémités de certaines courbes.
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    t = x;
    for _ in 0..32 {
        let value = bezier(t, x1, x2);
        if (value - x).abs() < 1e-6 {
            break;
        }
        if value < x {
            low = t;
        } else {
            high = t;
        }
        t = (low + high) / 2.0;
    }
    t
}

// ── Les courbes du thème (`--ease-*`) ──────────────────────────────────────
pub fn ease_out() -> impl Fn(f32) -> f32 + Clone {
    cubic_bezier(0.23, 1.0, 0.32, 1.0)
}

pub fn ease_in_out() -> impl Fn(f32) -> f32 + Clone {
    cubic_bezier(0.77, 0.0, 0.175, 1.0)
}

pub fn ease_spring() -> impl Fn(f32) -> f32 + Clone {
    cubic_bezier(0.34, 1.56, 0.64, 1.0)
}

pub fn ease_drawer() -> impl Fn(f32) -> f32 + Clone {
    cubic_bezier(0.32, 0.72, 0.0, 1.0)
}

// ── Les mots-clés CSS (`transition: … ease-out`) — et framer-motion, qui
// donne les mêmes valeurs à `"easeOut"`, `"easeIn"`, `"easeInOut"`. ─────────
pub fn ease_css() -> impl Fn(f32) -> f32 + Clone {
    cubic_bezier(0.25, 0.1, 0.25, 1.0)
}

pub fn ease_in_css() -> impl Fn(f32) -> f32 + Clone {
    cubic_bezier(0.42, 0.0, 1.0, 1.0)
}

pub fn ease_out_css() -> impl Fn(f32) -> f32 + Clone {
    cubic_bezier(0.0, 0.0, 0.58, 1.0)
}

pub fn ease_in_out_css() -> impl Fn(f32) -> f32 + Clone {
    cubic_bezier(0.42, 0.0, 0.58, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bornes_et_milieu() {
        let ease = ease_out_css();
        assert_eq!(ease(0.0), 0.0);
        assert_eq!(ease(1.0), 1.0);
        // Valeur de référence (navigateur) : ease-out à 50 % ≈ 0,6847.
        assert!((ease(0.5) - 0.6847).abs() < 1e-3);
        let linear = cubic_bezier(0.0, 0.0, 1.0, 1.0);
        assert!((linear(0.3) - 0.3).abs() < 1e-4);
    }
}
