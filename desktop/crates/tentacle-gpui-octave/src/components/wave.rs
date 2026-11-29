//! Une VAGUE — `motion/wavePath.ts`, PURE : une suite de demi-périodes en courbes quadratiques lissées (crêtes un
//! peu pointues, creux ronds), qui se RÉPÈTE toutes les `period` unités — décalée d'une période, elle retombe sur
//! elle-même. Et de quoi peindre son CORPS (la vague remplie jusqu'au fond) dans une boîte : la mer du lecteur
//! « En cours » (`shell/ocean/`), l'image d'une ambiance (`mood_card.rs`).

use gpui::{App, Background, Bounds, IntoElement, PathBuilder, Pixels, Window, canvas, point, prelude::*, px};

/// La forme d'une vague, en unités de son dessin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wave {
    /// Longueur d'une crête à la suivante.
    pub period: f32,
    /// Hauteur de la crête au-dessus de la ligne de flottaison.
    pub amplitude: f32,
    /// La ligne de flottaison (y).
    pub baseline: f32,
    /// Décalage de phase (une crête plus tôt ou plus tard).
    pub phase: f32,
}

/// Le départ d'un tracé, puis ses demi-périodes : (contrôle, fin) d'une courbe quadratique.
pub type Curves = ((f32, f32), Vec<((f32, f32), (f32, f32))>);

impl Wave {
    /// La vague entre `from` et `to` : crête puis creux, calée sur sa phase (une crête tombe toujours aux mêmes
    /// abscisses, quel que soit `from`).
    pub fn curves(&self, from: f32, to: f32) -> Curves {
        let half = self.period / 2.0;
        let start = self.phase + ((from - self.phase) / self.period).floor() * self.period;
        let mut curves = Vec::new();
        let (mut x, mut up) = (start, true);
        while x < to {
            let swing = if up { -2.0 } else { 2.0 } * self.amplitude;
            curves.push(((x + half / 2.0, self.baseline + swing), (x + half, self.baseline)));
            x += half;
            up = !up;
        }
        ((start, self.baseline), curves)
    }
}

/// Comment un dessin se pose dans sa boîte.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// La taille du dessin (le `viewBox`), étiré sur toute la boîte.
    pub width: f32,
    pub height: f32,
    /// Un glissement horizontal, en unités du dessin.
    pub shift: f32,
    /// L'étirement des crêtes depuis le fond (`scaleY`, origine en bas) : 1, la forme telle quelle.
    pub lift: f32,
}

impl Frame {
    /// Le point de la boîte où tombe un point du dessin.
    pub fn place(&self, bounds: Bounds<Pixels>, (x, y): (f32, f32)) -> gpui::Point<Pixels> {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let (sx, sy) = (width / self.width, height / self.height);
        let bottom = f32::from(bounds.origin.y) + height;
        point(
            px(f32::from(bounds.origin.x) + (x + self.shift) * sx),
            px(bottom - (self.height - y) * sy * self.lift),
        )
    }

    /// Les bornes du dessin qui couvrent la boîte (une période de marge de chaque côté).
    fn span(&self, wave: Wave) -> (f32, f32) {
        (-self.shift - wave.period, -self.shift + self.width + wave.period)
    }
}

/// Trace la vague dans `path`, à sa place dans la boîte ; rend l'abscisse (du dessin) de son départ et de sa fin.
pub fn trace(path: &mut PathBuilder, wave: Wave, frame: Frame, bounds: Bounds<Pixels>) -> (f32, f32) {
    let (from, to) = frame.span(wave);
    let (start, curves) = wave.curves(from, to);
    path.move_to(frame.place(bounds, start));
    for (control, end) in &curves {
        path.curve_to(frame.place(bounds, *end), frame.place(bounds, *control));
    }
    (start.0, curves.last().map_or(start.0, |(_, (x, _))| *x))
}

/// Peint le CORPS de la vague (`waveBodyPath`) : la vague, refermée par le fond de sa boîte.
pub fn paint_body(window: &mut Window, wave: Wave, frame: Frame, bounds: Bounds<Pixels>, fill: impl Into<Background>) {
    let mut body = PathBuilder::fill();
    let (first, last) = trace(&mut body, wave, frame, bounds);
    let floor = |x: f32| frame.place(bounds, (x, frame.height));
    body.line_to(floor(last));
    body.line_to(floor(first));
    body.close();
    if let Ok(body) = body.build() {
        window.paint_path(body, fill);
    }
}

/// Un canevas qui remplit sa boîte de corps de vagues, du plus lointain au plus proche (`absolute`, `size_full`).
pub fn bodies(waves: Vec<(Wave, Background)>, frame: Frame) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
                return;
            }
            for (wave, fill) in waves {
                paint_body(window, wave, frame, bounds, fill);
            }
        },
    )
    .absolute()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_vague_commence_par_une_crete_et_alterne() {
        let wave = Wave {
            period: 300.0,
            amplitude: 12.0,
            baseline: 30.0,
            phase: 110.0,
        };
        let ((x0, y0), curves) = wave.curves(0.0, 600.0);
        // Calée sur sa phase (110), une période avant le bord gauche.
        assert_eq!((x0, y0), (-190.0, 30.0));
        let ((cx, cy), (x1, y1)) = curves[0];
        assert_eq!(
            (cx, cy, x1, y1),
            (-115.0, 6.0, -40.0, 30.0),
            "la crête : deux amplitudes au contrôle"
        );
        assert_eq!(curves[1].0.1, 54.0, "puis le creux");
        assert!(
            curves.last().is_some_and(|(_, (x, _))| *x >= 600.0),
            "elle couvre toute la largeur"
        );
        // Le même tracé une période plus loin.
        assert_eq!(wave.curves(300.0, 900.0).0.0, 110.0);
    }

    #[test]
    fn un_dessin_se_pose_dans_sa_boite() {
        let bounds = Bounds::new(point(px(10.0), px(20.0)), gpui::size(px(320.0), px(240.0)));
        let frame = Frame {
            width: 160.0,
            height: 120.0,
            shift: 0.0,
            lift: 1.0,
        };
        assert_eq!(frame.place(bounds, (0.0, 0.0)), point(px(10.0), px(20.0)));
        assert_eq!(frame.place(bounds, (160.0, 120.0)), point(px(330.0), px(260.0)));
        // Glissé de dix unités à gauche, crêtes étirées de moitié depuis le fond.
        let moved = Frame {
            shift: -10.0,
            lift: 1.5,
            ..frame
        };
        assert_eq!(moved.place(bounds, (10.0, 100.0)), point(px(10.0), px(200.0)));
    }
}
