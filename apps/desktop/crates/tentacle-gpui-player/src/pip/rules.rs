//! Où poser la fenêtre PiP et à quelle taille — les règles de la coquille CEF
//! (`pip/rules/pip_placement.cpp`, `pip_frame.cpp`, d'après `pipPlacement.ts` d'Electron) :
//! le même coin, la même marge, les mêmes bornes. PUR : coordonnées en points, origine en HAUT
//! à gauche de l'écran principal (l'adaptateur AppKit convertit).

/// Un rectangle en points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Box2 {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// En deçà, les commandes du PiP ne tiennent plus — taille de la VIDÉO.
pub const MIN_VIDEO_WIDTH: f64 = 256.0;
pub const MIN_VIDEO_HEIGHT: f64 = 144.0;
/// La marge du PiP au bord de l'écran (flottant) ou de l'application (ancré).
pub const MARGIN: f64 = 20.0;
/// La plus grande largeur de vidéo, en part de l'écran (flottant) ou de l'app (ancré).
pub const MAX_SHARE_FLOATING: f64 = 0.6;
pub const MAX_SHARE_DOCKED: f64 = 0.45;

/// `Math.round` de JavaScript (les règles d'origine), pas l'arrondi de Rust.
pub(super) fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// Le ratio de l'image (largeur / hauteur) ; illisible, il vaut 16:9.
pub fn safe_aspect(aspect: f64) -> f64 {
    if aspect.is_finite() && aspect > 0.1 {
        aspect
    } else {
        16.0 / 9.0
    }
}

/// Le PiP a-t-il un mode DÉTACHÉ, et son bouton (`pip_dock-glyph` / `pip_undock-glyph`) ? macOS et
/// Windows, oui. Linux, non (05/12/2026, demande de Damien : « supprime le bouton ranger ») : un
/// seul mode, ancré dans la page ; un mode détaché demandé s'y lit comme ancré.
pub fn detaches() -> bool {
    !cfg!(target_os = "linux")
}

/// La part permise de la zone, selon le mode : 60 % de l'écran flottant, 45 % de l'app ancré.
pub fn max_share(docked: bool) -> f64 {
    if docked { MAX_SHARE_DOCKED } else { MAX_SHARE_FLOATING }
}

/// Les bornes de la largeur de la VIDÉO — la MÊME règle pour la molette, un bord tiré et la taille
/// retenue, sur les trois systèmes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidthLimits {
    pub min: f64,
    pub max: f64,
}

impl WidthLimits {
    /// La largeur ramenée dans les bornes (le minimum l'emporte ; illisible : le minimum).
    pub fn clamp(&self, width: f64) -> f64 {
        if width.is_finite() {
            width.min(self.max).max(self.min)
        } else {
            self.min
        }
    }
}

/// Au moins la taille où les boutons tiennent (256 × 144) ; au plus la part `max_share` de `area`,
/// en largeur ET en hauteur (une image verticale ne dépasse pas l'écran).
pub fn width_limits(aspect: f64, area: &Box2, max_share: f64) -> WidthLimits {
    let aspect = safe_aspect(aspect);
    let min = MIN_VIDEO_WIDTH.max(MIN_VIDEO_HEIGHT * aspect);
    let max = (area.width * max_share).min(area.height * max_share * aspect);
    WidthLimits { min, max: max.max(min) }
}

/// La taille de la fenêtre pour une vidéo demandée : bornée par le minimum et par la part
/// permise de `area`, au ratio de l'image (`aspect` = largeur / hauteur).
pub fn window_size(width: f64, height: f64, aspect: f64, area: &Box2, max_share: f64) -> (f64, f64) {
    let aspect = safe_aspect(aspect);
    let limits = width_limits(aspect, area, max_share);
    let wanted = if height > 0.0 && width <= 0.0 {
        height * aspect
    } else {
        width
    };
    let w = js_round(limits.clamp(wanted));
    (w, js_round(w / aspect))
}

/// Le coin bas-droit de `area`, à la marge du bord.
pub fn corner_placement(width: f64, height: f64, area: &Box2) -> Box2 {
    Box2 {
        x: js_round(area.x + area.width - width - MARGIN),
        y: js_round(area.y + area.height - height - MARGIN),
        width,
        height,
    }
}

/// Le cadre gardé dans `area`.
pub fn clamp_visible(b: &Box2, area: &Box2) -> Box2 {
    let x = b.x.min(area.x + area.width - b.width).max(area.x);
    let y = b.y.min(area.y + area.height - b.height).max(area.y);
    Box2 {
        x: js_round(x),
        y: js_round(y),
        ..*b
    }
}

/// Une nouvelle taille (bascule de mode, nouveau ratio) : le coin le plus proche du bord de
/// `area` reste fixe — le PiP rangé en bas à droite grandit vers le haut et la gauche.
pub fn resize_in_place(before: &Box2, width: f64, height: f64, area: &Box2) -> Box2 {
    let right = before.x + before.width / 2.0 > area.x + area.width / 2.0;
    let bottom = before.y + before.height / 2.0 > area.y + area.height / 2.0;
    let x = if right {
        before.x + before.width - width
    } else {
        before.x
    };
    let y = if bottom {
        before.y + before.height - height
    } else {
        before.y
    };
    clamp_visible(&Box2 { x, y, width, height }, area)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Box2 = Box2 {
        x: 0.0,
        y: 25.0,
        width: 1512.0,
        height: 924.0,
    };

    #[test]
    fn only_linux_has_a_single_mode() {
        assert_eq!(detaches(), !cfg!(target_os = "linux"));
    }

    #[test]
    fn the_pip_goes_to_the_bottom_right_corner_at_the_margin() {
        let b = corner_placement(400.0, 225.0, &SCREEN);
        assert_eq!((b.x, b.y), (1512.0 - 400.0 - 20.0, 25.0 + 924.0 - 225.0 - 20.0));
    }

    #[test]
    fn sizes_keep_the_ratio_and_the_bounds() {
        assert_eq!(
            window_size(100.0, 0.0, 16.0 / 9.0, &SCREEN, MAX_SHARE_FLOATING),
            (256.0, 144.0)
        );
        let (w, h) = window_size(5000.0, 0.0, 2.39, &SCREEN, MAX_SHARE_FLOATING);
        assert_eq!(w, js_round(1512.0 * 0.6));
        assert_eq!(h, js_round(w / 2.39));
        // Une image très large garde la hauteur minimale.
        assert_eq!(
            window_size(256.0, 0.0, 4.0, &SCREEN, MAX_SHARE_FLOATING),
            (576.0, 144.0)
        );
    }

    #[test]
    fn the_bounds_follow_the_ratio_and_the_area() {
        let wide = width_limits(16.0 / 9.0, &SCREEN, MAX_SHARE_FLOATING);
        assert_eq!((wide.min, wide.max), (256.0, 1512.0 * 0.6));
        // Une image verticale : bornée par la HAUTEUR de la zone, jamais plus haute que sa part.
        let tall = width_limits(9.0 / 16.0, &SCREEN, MAX_SHARE_FLOATING);
        assert_eq!(tall.max, 924.0 * 0.6 * 9.0 / 16.0);
        // (au point près : 312 de large, arrondi, font 555 de haut pour 554,4 permis)
        assert_eq!(
            window_size(5000.0, 0.0, 9.0 / 16.0, &SCREEN, MAX_SHARE_FLOATING),
            (312.0, 555.0)
        );
        // Ancré : 45 % de la zone ; une zone minuscule garde le minimum.
        assert_eq!(width_limits(16.0 / 9.0, &SCREEN, max_share(true)).max, 1512.0 * 0.45);
        let tiny = Box2 {
            x: 0.0,
            y: 0.0,
            width: 300.0,
            height: 200.0,
        };
        let limits = width_limits(16.0 / 9.0, &tiny, MAX_SHARE_FLOATING);
        assert_eq!((limits.min, limits.max), (256.0, 256.0));
        assert_eq!(limits.clamp(f64::NAN), 256.0);
        assert_eq!(wide.clamp(100.0), 256.0);
        assert_eq!(wide.clamp(600.0), 600.0);
        assert_eq!(wide.clamp(9000.0), 1512.0 * 0.6);
    }

    #[test]
    fn growing_in_the_bottom_right_corner_keeps_that_corner() {
        let before = corner_placement(400.0, 225.0, &SCREEN);
        let after = resize_in_place(&before, 480.0, 270.0, &SCREEN);
        assert_eq!(after.x + after.width, before.x + before.width);
        assert_eq!(after.y + after.height, before.y + before.height);
    }

    #[test]
    fn a_box_never_leaves_the_area() {
        let b = clamp_visible(
            &Box2 {
                x: -50.0,
                y: 2000.0,
                width: 300.0,
                height: 170.0,
            },
            &SCREEN,
        );
        assert_eq!((b.x, b.y), (0.0, 25.0 + 924.0 - 170.0));
    }
}
