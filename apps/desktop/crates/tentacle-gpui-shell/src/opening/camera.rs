//! LA CAMÉRA : ce qui dépend de la fenêtre, donc ne se lit pas dans un tableau — la fenêtre qui s'allume dans la vitre
//! du poulpe, à ses proportions, le cadrage de départ (le logo entier, centré) et le zoom d'arrivée (elle EST la
//! fenêtre, l'app y est à l'échelle 1). Le jumeau de `introLit.ts` et `introCamera.ts`, tenu par les cas de parité que
//! le script de génération écrit (`score::CAMERA_CASES`). PUR, testé.
//!
//! UN écart au mobile, voulu : là-bas la fenêtre allumée dépasse l'app de 8 % (coins ronds, marge), et la bande qui
//! reste prend la couleur du fond — invisible. Ici une image va jusqu'au bord de la page : la bande se lisait comme un
//! second cadre. L'app remplit donc sa fenêtre allumée, bord à bord d'un bout à l'autre ; ses coins, ronds dans la
//! vitre, se redressent pendant la plongée.
use super::score::{DIVE, DRIFT, INNER, LOGO_CENTER, LOGO_UNITS, TARGET};
use super::track::{Affine, Rect, at};

/// La vitre qu'on laisse voir autour de la fenêtre allumée (unités du logo).
const LIT_MARGIN: f32 = 3.0;
/// L'arrondi de la fenêtre allumée, rapporté à son plus petit côté.
const LIT_CORNER: f32 = 0.1;

/// La fenêtre allumée : la plus grande de ces proportions qui tienne dans la vitre, centrée.
pub(super) fn lit_window(width: f32, height: f32) -> Rect {
    let aspect = width / height;
    if !aspect.is_finite() || aspect <= 0.0 {
        return INNER;
    }
    let room = (INNER.width - LIT_MARGIN * 2.0, INNER.height - LIT_MARGIN * 2.0);
    let lit_width = room.0.min(room.1 * aspect);
    let lit_height = lit_width / aspect;
    Rect {
        x: INNER.x + (INNER.width - lit_width) / 2.0,
        y: INNER.y + (INNER.height - lit_height) / 2.0,
        width: lit_width,
        height: lit_height,
        radius: lit_width.min(lit_height) * LIT_CORNER,
    }
}

/// D'où part la caméra et où elle arrive, pour cette fenêtre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plan {
    width: f32,
    height: f32,
    lit: Rect,
    /// Points par unité du logo, au départ et à l'arrivée.
    from: f32,
    to: f32,
    /// Où est le centre de l'écran du poulpe par rapport à celui de la fenêtre, au départ (points).
    drift: (f32, f32),
}

impl Plan {
    pub(super) fn of(width: f32, height: f32) -> Self {
        let lit = lit_window(width, height);
        let from = (width * 0.78).min(height * 0.5).clamp(220.0, 420.0) / LOGO_UNITS;
        Self {
            width,
            height,
            lit,
            from,
            to: width / lit.width,
            drift: ((TARGET.0 - LOGO_CENTER.0) * from, (TARGET.1 - LOGO_CENTER.1) * from),
        }
    }

    pub(super) fn view(&self, t: f32) -> View {
        // Le zoom est géométrique : la vitesse perçue reste la même d'un bout à l'autre.
        let dived = at(DIVE, t);
        let zoom = self.from * (self.to / self.from).powf(dived);
        let rest = at(DRIFT, t);
        View {
            zoom,
            lit: Rect {
                radius: self.lit.radius * (1.0 - dived),
                ..self.lit
            },
            center: (
                self.width / 2.0 + self.drift.0 * rest,
                self.height / 2.0 + self.drift.1 * rest,
            ),
            window: (self.width, self.height),
            app: zoom / self.to,
        }
    }
}

/// La caméra à un instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct View {
    /// Points par unité du logo.
    pub zoom: f32,
    /// La fenêtre allumée : l'app, exactement.
    pub lit: Rect,
    /// Où est le centre de l'écran du poulpe, dans la fenêtre.
    center: (f32, f32),
    window: (f32, f32),
    /// L'échelle de l'app dans cet écran ; 1 à l'arrivée.
    pub app: f32,
}

impl View {
    /// Du repère du logo aux points de la fenêtre.
    pub(super) fn affine(&self) -> Affine {
        Affine::shift(self.center.0, self.center.1)
            .then(Affine::scale(self.zoom, self.zoom))
            .then(Affine::shift(-TARGET.0, -TARGET.1))
    }

    /// Le déplacement de l'app, après son échelle : son milieu est au milieu de l'écran du poulpe.
    pub(super) fn app_offset(&self) -> (f32, f32) {
        (
            self.center.0 - self.window.0 / 2.0 * self.app,
            self.center.1 - self.window.1 / 2.0 * self.app,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::score::{CAMERA_CASES, END_AT, LIT_AT};
    use super::*;

    fn near(what: &str, ours: f32, theirs: f32) {
        assert!(
            (ours - theirs).abs() <= theirs.abs() * 1e-4 + 2e-2,
            "{what} : {ours} au lieu de {theirs}"
        );
    }

    #[test]
    fn the_camera_is_the_one_of_the_shared_choreography() {
        for (width, height, lit, from, x, y) in CAMERA_CASES {
            let plan = Plan::of(*width, *height);
            near("fenêtre allumée, x", plan.lit.x, lit.x);
            near("fenêtre allumée, y", plan.lit.y, lit.y);
            near("fenêtre allumée, largeur", plan.lit.width, lit.width);
            near("fenêtre allumée, hauteur", plan.lit.height, lit.height);
            near("fenêtre allumée, coins", plan.lit.radius, lit.radius);
            near("zoom de départ", plan.from, *from);
            near("décalage, x", plan.drift.0, *x);
            near("décalage, y", plan.drift.1, *y);
        }
    }

    #[test]
    fn the_app_arrives_at_its_own_size_and_place() {
        let plan = Plan::of(1440.0, 900.0);
        let end = plan.view(END_AT);
        assert!((end.app - 1.0).abs() < 1e-5);
        let (x, y) = end.app_offset();
        assert!(x.abs() < 1e-2 && y.abs() < 1e-2);
        assert_eq!(end.lit.radius, 0.0);
    }

    #[test]
    fn the_app_fills_the_lit_window_edge_to_edge_all_along() {
        for (width, height, ..) in CAMERA_CASES {
            let plan = Plan::of(*width, *height);
            for t in [LIT_AT, 2000.0, 2300.0, END_AT] {
                let view = plan.view(t);
                let (left, top) = view.app_offset();
                let lit = view.affine().apply((view.lit.x, view.lit.y));
                let far = view
                    .affine()
                    .apply((view.lit.x + view.lit.width, view.lit.y + view.lit.height));
                near("bord gauche", lit.0, left);
                near("bord haut", lit.1, top);
                near("bord droit", far.0, left + width * view.app);
                near("bord bas", far.1, top + height * view.app);
            }
        }
    }
}
