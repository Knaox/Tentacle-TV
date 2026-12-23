//! PEINDRE UNE FORME du logo : ses triangles, portés où la caméra et sa piste la mettent, son aplat ou son dégradé.
//! Tout est vectoriel : le poulpe reste net d'un bout à l'autre de la plongée, sans image ni plaque de relais.
//!
//! Un dégradé de GPUI va d'une couleur à une autre, dans la boîte VISIBLE de la forme : on lui donne les places
//! équivalentes à celles du logo, et une troisième couleur se peint par-dessus, de transparente à pleine — le même
//! mélange, sans couture.
use gpui::{
    Background, Bounds, Path, PathVertex, Pixels, Window, linear_color_stop, linear_gradient, point, px, rgba, size,
};

use super::outline::{At, Mesh};
use super::track::{Affine, Fill, Stop};

pub(super) enum Ink {
    Flat(u32),
    /// Un dégradé du logo, dans son repère.
    Blend {
        from: At,
        to: At,
        stops: &'static [Stop],
    },
}

impl Ink {
    pub(super) fn blend(fill: &Fill) -> Self {
        Self::blend_in(fill, Affine::IDENTITY)
    }

    /// Un dégradé écrit dans un repère à part (le chapeau).
    pub(super) fn blend_in(fill: &Fill, place: Affine) -> Self {
        Self::Blend {
            from: place.apply(fill.from),
            to: place.apply(fill.to),
            stops: fill.stops,
        }
    }
}

pub(super) struct Figure {
    pub mesh: Mesh,
    pub ink: Ink,
}

fn faded(color: u32, opacity: f32) -> gpui::Rgba {
    let mut color = rgba(color);
    color.a *= opacity;
    color
}

/// Les places d'un dégradé : l'angle et les deux parts que le nuanceur de GPUI attend pour aller de `from` à `to`
/// dans cette boîte (largeur, hauteur, milieu). Sa direction est écrasée du côté court de la boîte : on la dilate
/// d'autant. PUR, testé.
fn places(from: At, to: At, middle: At, (width, height): (f32, f32)) -> (f32, f32, f32) {
    let length = (to.0 - from.0).hypot(to.1 - from.1).max(1e-6);
    let along = ((to.0 - from.0) / length, (to.1 - from.1) / length);
    let stretched = if width > height {
        (along.0, along.1 * width / height)
    } else {
        (along.0 * height / width, along.1)
    };
    let angle = stretched.1.atan2(stretched.0).to_degrees() + 90.0;
    let side = if along.0.abs() > along.1.abs() { width } else { height };
    let part = |at: At| ((at.0 - middle.0) * along.0 + (at.1 - middle.1) * along.1 + side / 2.0) / side;
    (angle, part(from), part(to))
}

impl Figure {
    /// La peint à sa place ; `opacity` : la sienne, celles de ses groupes comprises.
    pub(super) fn paint(&self, place: Affine, opacity: f32, window: &mut Window) {
        paint(&self.mesh, &self.ink, place, opacity, window);
    }
}

pub(super) fn paint(mesh: &[At], ink: &Ink, place: Affine, opacity: f32, window: &mut Window) {
    if opacity <= 0.001 || mesh.is_empty() {
        return;
    }
    let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    let vertices: Vec<PathVertex<Pixels>> = mesh
        .iter()
        .map(|at| {
            let (x, y) = place.apply(*at);
            low = (low.0.min(x), low.1.min(y));
            high = (high.0.max(x), high.1.max(y));
            PathVertex {
                xy_position: point(px(x), px(y)),
                st_position: point(0.0, 1.0),
                content_mask: Default::default(),
            }
        })
        .collect();
    let bounds = Bounds::new(
        point(px(low.0), px(low.1)),
        size(px(high.0 - low.0), px(high.1 - low.1)),
    );
    let seen = bounds.intersect(&window.content_mask().bounds);
    if seen.is_empty() {
        return;
    }
    let mut path = Path::new(bounds.origin);
    path.bounds = bounds;
    path.vertices = vertices;
    let (from, to, stops) = match ink {
        Ink::Flat(color) => {
            window.paint_path(path, faded(*color, opacity));
            return;
        }
        Ink::Blend { from, to, stops } => (place.apply(*from), place.apply(*to), stops),
    };
    let middle = seen.center();
    let (angle, start, end) = places(
        from,
        to,
        (f32::from(middle.x), f32::from(middle.y)),
        (f32::from(seen.size.width), f32::from(seen.size.height)),
    );
    let at = |stop: &Stop| start + (end - start) * stop.at;
    for (index, pair) in stops.windows(2).enumerate() {
        // La première paire couvre la forme ; chaque suivante s'y mêle, de rien à pleine.
        let opening = if index == 0 {
            faded(pair[0].color, opacity)
        } else {
            faded(pair[1].color, 0.0)
        };
        let blend: Background = linear_gradient(
            angle,
            linear_color_stop(opening, at(&pair[0])),
            linear_color_stop(faded(pair[1].color, opacity), at(&pair[1])),
        );
        window.paint_path(path.clone(), blend);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le nuanceur de GPUI (`fill_color`, le même calcul en Metal, WGSL et HLSL), pour vérifier nos places.
    fn shaded(angle: f32, at: At, middle: At, (width, height): (f32, f32)) -> f32 {
        let radians = (angle - 90.0).to_radians();
        let mut along = (radians.cos(), radians.sin());
        if width > height {
            along.1 *= height / width;
        } else {
            along.0 *= width / height;
        }
        let length = along.0.hypot(along.1);
        let t = ((at.0 - middle.0) * along.0 + (at.1 - middle.1) * along.1) / length;
        if along.0.abs() > along.1.abs() {
            (t + width / 2.0) / width
        } else {
            (t + height / 2.0) / height
        }
    }

    #[test]
    fn a_gradient_of_the_logo_keeps_its_ends_in_any_box() {
        for (from, to) in [
            ((46.0, 26.0), (196.0, 214.0)),
            ((0.0, 118.0), (0.0, 230.0)),
            ((114.0, 134.0), (142.0, 166.0)),
            ((10.0, 5.0), (-90.0, 12.0)),
        ] {
            for (middle, sides) in [((120.0, 150.0), (129.0, 97.0)), ((40.0, 300.0), (30.0, 240.0))] {
                let (angle, start, end) = places(from, to, middle, sides);
                assert!((shaded(angle, from, middle, sides) - start).abs() < 1e-3);
                assert!((shaded(angle, to, middle, sides) - end).abs() < 1e-3);
                assert!(end > start);
            }
        }
    }
}
