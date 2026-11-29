//! Les VOILES de l'habillage (`GlassScrim`, `playerGlassScrim.css`) : un dégradé noir en haut
//! (160 px) et en bas (260 px), à quatre arrêts — 0,78 au bord, 0,72 à 42 %, 0,3 à 72 %, 0 au
//! bout —, PERCÉ sous les formes d'encre (le rond, les capsules) comme le masque SVG de la
//! référence : l'encre se pose sur la vidéo, jamais sur le voile.
//!
//! GPUI ne sait ni effacer ni plus de deux arrêts : le voile est peint en TRANCHES qui évitent les
//! formes ; les coins d'une forme arrondie sont peints par la bordure épaisse d'un cadre rogné au
//! rectangle de la forme (son bord intérieur est l'arrondi de la forme).

use gpui::{
    Background, Div, ParentElement, Pixels, Rgba, Styled, div, linear_color_stop, linear_gradient,
    prelude::FluentBuilder, px,
};

use super::tokens::{SCRIM_STOPS, black};

/// Une forme d'encre posée sur le voile, dans le repère du voile (points).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
}

/// Un dégradé vertical : `top` en haut, `bottom` en bas.
pub fn vertical(top: Rgba, bottom: Rgba) -> Background {
    linear_gradient(180.0, linear_color_stop(top, 0.0), linear_color_stop(bottom, 1.0))
}

/// L'opacité du voile à la fraction `f` de sa hauteur, comptée depuis son bord sombre.
pub fn alpha_at(f: f32) -> f32 {
    let f = f.clamp(0.0, 1.0);
    for pair in SCRIM_STOPS.windows(2) {
        let ((start, near), (end, far)) = (pair[0], pair[1]);
        if f <= end {
            return near + (far - near) * ((f - start) / (end - start));
        }
    }
    0.0
}

/// Les coupes horizontales du voile (en points depuis son HAUT) : ses arrêts et les bords des formes.
fn cuts(height: f32, from_top: bool, holes: &[Hole]) -> Vec<f32> {
    let mut cuts: Vec<f32> = SCRIM_STOPS
        .iter()
        .map(|(stop, _)| {
            if from_top {
                stop * height
            } else {
                height - stop * height
            }
        })
        .collect();
    for hole in holes {
        cuts.push(hole.y.clamp(0.0, height));
        cuts.push((hole.y + hole.height).clamp(0.0, height));
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    cuts
}

/// Le voile d'un bord, de `height` points sur `width` ; `from_top` : le bord sombre est en haut.
pub fn scrim(width: Pixels, height: Pixels, from_top: bool, opacity: f32, holes: &[Hole]) -> Div {
    let (width, height) = (f32::from(width), f32::from(height));
    let alpha = |y: f32| alpha_at(if from_top { y / height } else { 1.0 - y / height });
    let mut layer = div().absolute().left_0().right_0().h(px(height)).opacity(opacity);
    for pair in cuts(height, from_top, holes).windows(2) {
        let (top, bottom) = (pair[0], pair[1]);
        let fill = vertical(black(alpha(top)), black(alpha(bottom)));
        let slice = |x: f32, w: f32| div().absolute().top(px(top)).left(px(x)).w(px(w)).h(px(bottom - top));
        let mut inside: Vec<&Hole> = holes
            .iter()
            .filter(|hole| hole.y < bottom - 0.01 && hole.y + hole.height > top + 0.01)
            .collect();
        inside.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut x = 0.0;
        for hole in inside {
            layer = layer
                .when(hole.x > x, |layer| layer.child(slice(x, hole.x - x).bg(fill)))
                .child(slice(hole.x, hole.width).overflow_hidden().child(corners(
                    hole,
                    top,
                    alpha((top + bottom) / 2.0),
                )));
            x = hole.x + hole.width;
        }
        layer = layer.when(width > x, |layer| layer.child(slice(x, width - x).bg(fill)));
    }
    layer
}

/// Les coins d'une forme : un cadre à bordure épaisse dont le vide intérieur EST la forme ; rogné
/// par la tranche, il n'en reste que ce qui dépasse de l'arrondi.
fn corners(hole: &Hole, slice_top: f32, alpha: f32) -> Div {
    let thick = hole.radius.max(1.0);
    div()
        .absolute()
        .left(px(-thick))
        .top(px(hole.y - thick - slice_top))
        .w(px(hole.width + thick * 2.0))
        .h(px(hole.height + thick * 2.0))
        .rounded(px(hole.radius + thick))
        .border(px(thick))
        .border_color(black(alpha))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scrim_follows_its_four_stops() {
        assert!((alpha_at(0.0) - 0.78).abs() < 1e-6);
        assert!((alpha_at(0.42) - 0.72).abs() < 1e-6);
        assert!((alpha_at(0.72) - 0.3).abs() < 1e-6);
        assert!(alpha_at(1.0).abs() < 1e-6);
        assert!((alpha_at(0.21) - 0.75).abs() < 1e-6);
    }

    #[test]
    fn the_cuts_hold_the_stops_and_the_edges_of_each_shape() {
        let hole = Hole {
            x: 24.0,
            y: 190.0,
            width: 134.0,
            height: 50.0,
            radius: 25.0,
        };
        let cuts = cuts(260.0, false, &[hole, Hole { x: 1198.0, ..hole }]);
        let expected = [0.0, 72.8, 150.8, 190.0, 240.0, 260.0];
        assert_eq!(cuts.len(), expected.len());
        assert!(
            cuts.iter()
                .zip(expected)
                .all(|(cut, expected)| (cut - expected).abs() < 0.01)
        );
    }
}
