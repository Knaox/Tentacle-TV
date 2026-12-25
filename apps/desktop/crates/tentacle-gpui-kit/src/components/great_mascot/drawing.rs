//! Le DESSIN de la grande mascotte : celui de `brand/` (le SVG du kit), jamais redessiné. On n'en
//! détache que les pupilles, relues du fichier (centre, rayon, couleur), pour les déplacer dans leur
//! œil ; et l'on ne rend que la part visible, à la taille des pixels de l'écran. PUR.
use std::sync::OnceLock;

use gpui::{AssetSource, Bounds, Pixels, Point, Rgba, point, px, size};

use crate::icons::{Assets, Icon};
use crate::theme;

/// Le côté du dessin, dans ses unités.
const UNITS: f32 = 240.0;
/// `.beast svg` : haut comme 128 % de la page, à 7 % du haut (`app.css`).
const HEIGHT: f32 = 1.28;
const TOP: f32 = 0.07;
/// Rien du dessin ne dépasse ce trait à gauche : dans une boîte étroite, il se cale dessus et c'est le
/// bord de la fenêtre qui le coupe, jamais une ligne nette au milieu de la page.
const LEFTMOST: f32 = 52.0;
/// Le grand côté de l'image : au-delà, elle ne se voit pas mieux (des aplats et des courbes), et elle pèse
/// deux fois, en mémoire et dans la carte. À 1280 : 11 Mo en tout pour la fenêtre de 1440 sur Retina.
const LONGEST: f32 = 1280.0;

/// Un disque du dessin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dot {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub color: Rgba,
}

/// Le dessin sans ses pupilles, ses yeux, ses pupilles et leurs reflets.
pub(super) struct Drawing {
    pub base: String,
    pub eyes: Vec<Dot>,
    pub pupils: Vec<Dot>,
}

fn attribute(tag: &str, name: &str) -> Option<f32> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let end = tag[start..].find('"')?;
    tag[start..start + end].parse().ok()
}

/// Lit le dessin. Les yeux : deux disques blancs de 15,5 ; les pupilles : deux disques d'encre de 8 et
/// deux reflets blancs de 3. Un dessin qui aurait changé reste entier, et ne regarde nulle part.
fn read(svg: &str) -> Drawing {
    let (mut base, mut eyes, mut pupils) = (String::with_capacity(svg.len()), Vec::new(), Vec::new());
    let mut rest = svg;
    while let Some(at) = rest.find("<circle ") {
        let Some(end) = rest[at..].find("/>").map(|end| at + end + 2) else {
            break;
        };
        let tag = &rest[at..end];
        let dot = |color: u32| {
            Some(Dot {
                x: attribute(tag, "cx")?,
                y: attribute(tag, "cy")?,
                r: attribute(tag, "r")?,
                color: theme::hex(color),
            })
        };
        let (ink, white) = (tag.contains("fill=\"#241040\""), tag.contains("fill=\"#fff\""));
        let radius = attribute(tag, "r");
        let pupil = match radius {
            Some(8.0) if ink => dot(0x0024_1040),
            Some(3.0) if white => dot(0x00FF_FFFF),
            _ => None,
        };
        base.push_str(&rest[..at]);
        match pupil {
            Some(dot) => pupils.push(dot),
            None => {
                if white && radius == Some(15.5) {
                    eyes.extend(dot(0x00FF_FFFF));
                }
                base.push_str(tag);
            }
        }
        rest = &rest[end..];
    }
    base.push_str(rest);
    if eyes.len() == 2 && pupils.len() == 4 {
        return Drawing { base, eyes, pupils };
    }
    Drawing {
        base: svg.to_owned(),
        eyes: Vec::new(),
        pupils: Vec::new(),
    }
}

pub(super) fn drawing() -> &'static Drawing {
    static DRAWING: OnceLock<Drawing> = OnceLock::new();
    DRAWING.get_or_init(|| {
        let bytes = Assets.load(Icon::TentacleLogo.path()).ok().flatten();
        read(&bytes.map_or_else(String::new, |bytes| String::from_utf8_lossy(&bytes).into_owned()))
    })
}

/// Où tombe le dessin dans une boîte : son coin et la taille d'une de ses unités.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    pub origin: Point<Pixels>,
    pub unit: f32,
}

impl Placement {
    pub fn of(room: Bounds<Pixels>) -> Self {
        let side = room.size.height * HEIGHT;
        let unit = f32::from(side) / UNITS;
        let centered = room.origin.x + (room.size.width - side) / 2.0;
        Self {
            origin: point(
                centered.max(room.origin.x - px(LEFTMOST * unit)),
                room.origin.y + room.size.height * TOP,
            ),
            unit,
        }
    }

    pub fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        self.origin + point(px(x * self.unit), px(y * self.unit))
    }

    /// La part du dessin que la boîte montre, en unités du dessin (arrondie dehors, à l'unité).
    /// Une boîte sans surface (fenêtre pas encore dimensionnée, ou réduite, sous Windows) n'en montre
    /// rien : l'unité y vaut zéro, et la division donnerait des NaN, que `clamp` refuse en paniquant.
    pub fn shown(&self, room: Bounds<Pixels>) -> Part {
        if room.is_empty() {
            return Part {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            };
        }
        let units = |length: Pixels| f32::from(length) / self.unit;
        let left = units(room.left() - self.origin.x).floor().clamp(0.0, UNITS);
        let top = units(room.top() - self.origin.y).floor().clamp(0.0, UNITS);
        let right = units(room.right() - self.origin.x).ceil().clamp(left, UNITS);
        let bottom = units(room.bottom() - self.origin.y).ceil().clamp(top, UNITS);
        Part {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        }
    }
}

/// Une part du dessin, en unités.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Part {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Part {
    /// Sa place dans la page.
    pub fn bounds(&self, placement: Placement) -> Bounds<Pixels> {
        Bounds::new(
            placement.at(self.x, self.y),
            size(px(self.width * placement.unit), px(self.height * placement.unit)),
        )
    }

    /// Ses pixels, pour `density` pixels par unité.
    pub fn pixels(&self, density: f32) -> (u32, u32) {
        let share = (LONGEST / (self.width.max(self.height) * density).max(1.0)).min(1.0);
        let along = |units: f32| ((units * density * share).ceil() as u32).max(2);
        (along(self.width), along(self.height))
    }
}

/// Le SVG de cette part, à rendre en `pixels`. GPUI rend un SVG au double de sa taille : on lui en dit
/// la moitié.
pub(super) fn part_svg(part: Part, pixels: (u32, u32)) -> String {
    let head = format!(
        "viewBox=\"{} {} {} {}\" preserveAspectRatio=\"none\" width=\"{}\" height=\"{}\"",
        part.x,
        part.y,
        part.width,
        part.height,
        pixels.0 as f32 / 2.0,
        pixels.1 as f32 / 2.0,
    );
    drawing()
        .base
        .replacen("viewBox=\"0 0 240 240\" width=\"240\" height=\"240\"", &head, 1)
}

/// L'INCIDENT (`saturate(.25) brightness(.8)`) : les couleurs s'en vont, il fait plus sombre.
pub(super) fn dimmed(color: [f32; 3]) -> [f32; 3] {
    const SATURATION: f32 = 0.25;
    const BRIGHTNESS: f32 = 0.8;
    let [r, g, b] = color;
    let grey = 0.213 * r + 0.715 * g + 0.072 * b;
    [r, g, b].map(|channel| (grey + (channel - grey) * SATURATION) * BRIGHTNESS)
}

/// De combien les pupilles s'écartent de leur repos quand le regard part vers `aim` (en unités, depuis
/// le milieu des yeux) : `min(6, distance ÷ 60)` de la maquette — et jamais hors de l'œil.
pub(super) fn gaze(drawing: &Drawing, aim: (f32, f32), distance: f32) -> (f32, f32) {
    let length = aim.0.hypot(aim.1).max(0.001);
    let mut reach = (distance / 60.0).min(6.0);
    let inks: Vec<&Dot> = drawing.pupils.iter().filter(|dot| dot.r > 5.0).collect();
    while reach > 0.0 {
        let (dx, dy) = (aim.0 / length * reach, aim.1 / length * reach);
        let inside = inks.iter().all(|pupil| {
            let (x, y) = (pupil.x + dx, pupil.y + dy);
            let near = |eye: &Dot| (x - eye.x).hypot(y - eye.y) + pupil.r <= eye.r;
            drawing.eyes.iter().any(near)
        });
        if inside {
            return (dx, dy);
        }
        reach -= 0.25;
    }
    (0.0, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(x: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(0.0)), size(px(width), px(height)))
    }

    #[test]
    fn the_drawing_gives_its_eyes_and_keeps_everything_else() {
        let drawing = drawing();
        assert_eq!((drawing.eyes.len(), drawing.pupils.len()), (2, 4));
        let svg = String::from_utf8(Assets.load(Icon::TentacleLogo.path()).unwrap().unwrap().into_owned()).unwrap();
        // Quatre disques de moins, rien d'autre.
        assert_eq!(svg.matches('<').count() - drawing.base.matches('<').count(), 4);
        assert_eq!(svg.matches("<path").count(), drawing.base.matches("<path").count());
    }

    #[test]
    fn a_changed_drawing_stays_whole() {
        let svg = "<svg><circle cx=\"1\" cy=\"1\" r=\"8\" fill=\"#241040\"/></svg>";
        assert_eq!(read(svg).base, svg);
        assert!(read(svg).pupils.is_empty());
    }

    #[test]
    fn the_beast_is_centered_and_never_cut_on_its_left() {
        let wide = Placement::of(room(702.0, 737.0, 900.0));
        assert_eq!(wide.origin.x + px(120.0 * wide.unit), px(702.0 + 368.5));
        // La boîte étroite de « Serveur injoignable » : calée à gauche, coupée à droite.
        let narrow = Placement::of(room(900.0, 531.0, 900.0));
        assert!(narrow.at(LEFTMOST, 0.0).x >= px(899.9));
        assert!(narrow.shown(room(900.0, 531.0, 900.0)).width < UNITS - LEFTMOST);
    }

    #[test]
    fn a_room_without_surface_shows_nothing() {
        for (width, height) in [(0.0, 0.0), (800.0, 0.0), (0.0, 600.0)] {
            let empty = room(0.0, width, height);
            let part = Placement::of(empty).shown(empty);
            assert_eq!((part.width, part.height), (0.0, 0.0), "{width} × {height}");
        }
    }

    #[test]
    fn an_image_is_never_larger_than_it_shows() {
        let part = Part {
            x: 40.0,
            y: 0.0,
            width: 160.0,
            height: 175.0,
        };
        // Un écran ordinaire : au pixel près.
        assert_eq!(part.pixels(4.0), (640, 700));
        let (width, height) = part.pixels(40.0);
        assert!(width <= 1280 && height <= 1280);
        assert!(part_svg(part, (100, 200)).contains("viewBox=\"40 0 160 175\""));
    }

    #[test]
    fn the_eyes_look_without_leaving_their_sockets() {
        let drawing = drawing();
        for step in 0..24 {
            let angle = step as f32 / 24.0 * std::f32::consts::TAU;
            let (dx, dy) = gaze(drawing, (angle.cos(), angle.sin()), 900.0);
            assert!(dx.hypot(dy) <= 6.001);
            for pupil in drawing.pupils.iter().filter(|dot| dot.r > 5.0) {
                let inside = |eye: &Dot| (pupil.x + dx - eye.x).hypot(pupil.y + dy - eye.y) + pupil.r <= eye.r + 0.01;
                assert!(drawing.eyes.iter().any(inside), "angle {angle}");
            }
        }
        assert_eq!(gaze(drawing, (0.0, 0.0), 0.0), (0.0, 0.0));
    }
}
