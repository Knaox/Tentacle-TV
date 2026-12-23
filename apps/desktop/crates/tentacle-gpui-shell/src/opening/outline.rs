//! LES CONTOURS du logo, en triangles et une fois pour toutes, dans son repère : lire un tracé SVG, border une courbe,
//! arrondir un triangle. Aucun recouvrement dans une même forme : à demi effacée, elle resterait d'un seul ton. PUR.
use std::f32::consts::{PI, TAU};

use gpui::{FillOptions, PathBuilder, PathStyle, point, px};

use super::track::{Affine, Circle, Rect};

pub(super) type At = (f32, f32);
/// Trois sommets par triangle.
pub(super) type Mesh = Vec<At>;

/// L'écart toléré à la courbe (unités) : la plongée agrandit le logo quinze fois, il reste sous le quart de point.
const TOLERANCE: f32 = 0.012;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Move(At),
    Line(At),
    Curve(At, At, At),
    Close,
}

/// Un tracé fait de M, L, C et Z en coordonnées absolues : tout ce que `brand/` écrit.
fn steps(path: &str) -> Vec<Step> {
    let mut numbers: Vec<f32> = Vec::new();
    let mut found = Vec::new();
    let mut command = ' ';
    let mut rest = path;
    loop {
        rest = rest.trim_start_matches([' ', ',']);
        let Some(first) = rest.chars().next() else { break };
        if first.is_ascii_alphabetic() {
            command = first;
            rest = &rest[1..];
            if first == 'Z' {
                found.push(Step::Close);
            }
            continue;
        }
        // « .12-.12 » et « 1.5.2 » : un signe ou un second point commence le nombre suivant.
        let mut dotted = first == '.';
        let end = rest[1..]
            .find(|c: char| {
                let ends = !(c.is_ascii_digit() || (c == '.' && !dotted));
                dotted |= c == '.';
                ends
            })
            .map_or(rest.len(), |at| at + 1);
        numbers.push(rest[..end].parse().unwrap_or_default());
        rest = &rest[end..];
        match (command, numbers.as_slice()) {
            ('M', [x, y]) => found.push(Step::Move((*x, *y))),
            ('L', [x, y]) => found.push(Step::Line((*x, *y))),
            ('C', [ax, ay, bx, by, x, y]) => found.push(Step::Curve((*ax, *ay), (*bx, *by), (*x, *y))),
            _ => continue,
        }
        numbers.clear();
    }
    found
}

/// L'intérieur d'un tracé.
pub(super) fn filled(path: &str, place: Affine) -> Mesh {
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions::tolerance(TOLERANCE)));
    let at = |p: At| {
        let (x, y) = place.apply(p);
        point(px(x), px(y))
    };
    for step in steps(path) {
        match step {
            Step::Move(to) => builder.move_to(at(to)),
            Step::Line(to) => builder.line_to(at(to)),
            Step::Curve(a, b, to) => builder.cubic_bezier_to(at(to), at(a), at(b)),
            Step::Close => builder.close(),
        }
    }
    let Ok(shape) = builder.build() else { return Mesh::new() };
    shape
        .vertices
        .iter()
        .map(|vertex| (f32::from(vertex.xy_position.x), f32::from(vertex.xy_position.y)))
        .collect()
}

/// Un éventail : le contour fermé `ring`, vu de `center`.
pub(super) fn fan(center: At, ring: &[At]) -> Mesh {
    closed(ring).flat_map(|(a, b)| [center, a, b]).collect()
}

/// Une bande entre deux contours fermés de même nombre de points.
pub(super) fn band(inside: &[At], outside: &[At]) -> Mesh {
    closed(inside)
        .zip(closed(outside))
        .flat_map(|((a, b), (c, d))| [a, c, b, b, c, d])
        .collect()
}

fn closed(ring: &[At]) -> impl Iterator<Item = (At, At)> + '_ {
    (0..ring.len()).map(|index| (ring[index], ring[(index + 1) % ring.len()]))
}

fn arc(center: At, radius: f32, from: f32, to: f32, count: usize) -> impl Iterator<Item = At> {
    (0..=count).map(move |index| {
        let angle = from + (to - from) * index as f32 / count as f32;
        (center.0 + radius * angle.cos(), center.1 + radius * angle.sin())
    })
}

/// Le contour d'un disque ou d'une ellipse.
pub(super) fn round(circle: &Circle) -> Vec<At> {
    const SIDES: usize = 96;
    (0..SIDES)
        .map(|index| {
            let (sin, cos) = (TAU * index as f32 / SIDES as f32).sin_cos();
            (circle.x + circle.rx * cos, circle.y + circle.ry * sin)
        })
        .collect()
}

/// Le contour d'un rectangle arrondi : le même nombre de points quel que soit le rayon.
pub(super) fn rounded(rect: Rect) -> Vec<At> {
    const CORNER: usize = 20;
    let (left, top) = (rect.x + rect.radius, rect.y + rect.radius);
    let (right, bottom) = (rect.x + rect.width - rect.radius, rect.y + rect.height - rect.radius);
    [
        ((right, bottom), 0.0),
        ((left, bottom), PI / 2.0),
        ((left, top), PI),
        ((right, top), PI * 1.5),
    ]
    .into_iter()
    .flat_map(|(center, from)| arc(center, rect.radius, from, from + PI / 2.0, CORNER))
    .collect()
}

/// Un polygone CONVEXE et son trait à joints ronds, d'un seul tenant (le bouton lecture). Sens horaire à l'écran.
pub(super) fn plump(path: &str, stroke: f32) -> Mesh {
    let corners: Vec<At> = steps(path)
        .into_iter()
        .filter_map(|step| match step {
            Step::Move(at) | Step::Line(at) => Some(at),
            _ => None,
        })
        .collect();
    let count = corners.len();
    let away = |from: At, to: At| (to.1 - from.1).atan2(to.0 - from.0) - PI / 2.0;
    let ring: Vec<At> = (0..count)
        .flat_map(|index| {
            let (before, at, after) = (
                corners[(index + count - 1) % count],
                corners[index],
                corners[(index + 1) % count],
            );
            let from = away(before, at);
            let turn = (away(at, after) - from).rem_euclid(TAU);
            arc(at, stroke / 2.0, from, from + turn, 24)
        })
        .collect();
    let middle = corners.iter().fold((0.0, 0.0), |sum, at| {
        (sum.0 + at.0 / count as f32, sum.1 + at.1 / count as f32)
    });
    fan(middle, &ring)
}

/// Une courbe (« M … C … ») bordée d'un trait à bouts ronds.
pub(super) fn stroked(path: &str, stroke: f32, place: Affine) -> Mesh {
    const PIECES: usize = 40;
    let found = steps(path);
    let [Step::Move(p0), Step::Curve(p1, p2, p3)] = found.as_slice() else {
        return Mesh::new();
    };
    let half = stroke / 2.0;
    let on = |t: f32| {
        let u = 1.0 - t;
        let mix =
            |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
        let slope = |a: f32, b: f32, c: f32, d: f32| u * u * (b - a) + 2.0 * u * t * (c - b) + t * t * (d - c);
        let at = (mix(p0.0, p1.0, p2.0, p3.0), mix(p0.1, p1.1, p2.1, p3.1));
        let heading = slope(p0.1, p1.1, p2.1, p3.1).atan2(slope(p0.0, p1.0, p2.0, p3.0));
        (at, heading)
    };
    let edge = |t: f32, side: f32| {
        let (at, heading) = on(t);
        let angle = heading + side * PI / 2.0;
        (at.0 + half * angle.cos(), at.1 + half * angle.sin())
    };
    let mut mesh = Mesh::new();
    for piece in 0..PIECES {
        let (from, to) = (piece as f32 / PIECES as f32, (piece + 1) as f32 / PIECES as f32);
        let (a, b, c, d) = (edge(from, -1.0), edge(from, 1.0), edge(to, -1.0), edge(to, 1.0));
        mesh.extend([a, b, c, c, b, d]);
    }
    for (t, turn) in [(0.0, PI / 2.0), (1.0, -PI / 2.0)] {
        let (at, heading) = on(t);
        let cap: Vec<At> = arc(at, half, heading + turn, heading + turn + PI, 20).collect();
        mesh.extend(cap.windows(2).flat_map(|pair| [at, pair[0], pair[1]]));
    }
    mesh.into_iter().map(|at| place.apply(at)).collect()
}

/// De `from`, dedans, jusqu'au bord d'un rectangle arrondi, dans la direction (unitaire) `along`.
pub(super) fn reach(rect: Rect, from: At, along: At) -> f32 {
    let (half_width, half_height) = (rect.width / 2.0, rect.height / 2.0);
    let (x, y) = (from.0 - rect.x - half_width, from.1 - rect.y - half_height);
    let side = |at: f32, speed: f32, half: f32| {
        if speed.abs() < 1e-6 {
            f32::INFINITY
        } else {
            (half * speed.signum() - at) / speed
        }
    };
    let flat = side(x, along.0, half_width).min(side(y, along.1, half_height));
    let hit = (x + along.0 * flat, y + along.1 * flat);
    let (cx, cy) = (half_width - rect.radius, half_height - rect.radius);
    if hit.0.abs() <= cx || hit.1.abs() <= cy {
        return flat;
    }
    // Il sort par un coin : l'arc, pas l'angle droit.
    let (dx, dy) = (x - cx * hit.0.signum(), y - cy * hit.1.signum());
    let half_b = dx * along.0 + dy * along.1;
    let c = dx * dx + dy * dy - rect.radius * rect.radius;
    -half_b + (half_b * half_b - c).max(0.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::super::score;
    use super::*;

    fn area(mesh: &[At]) -> f32 {
        mesh.chunks(3)
            .map(|t| ((t[1].0 - t[0].0) * (t[2].1 - t[0].1) - (t[2].0 - t[0].0) * (t[1].1 - t[0].1)).abs() / 2.0)
            .sum()
    }

    #[test]
    fn a_compact_path_is_read_like_a_spaced_one() {
        assert_eq!(
            steps("M0 -1C.12-.12 .12 -.12 1 0Z"),
            [
                Step::Move((0.0, -1.0)),
                Step::Curve((0.12, -0.12), (0.12, -0.12), (1.0, 0.0)),
                Step::Close
            ]
        );
        assert_eq!(
            steps("M 1 2 L 3.5 -4"),
            [Step::Move((1.0, 2.0)), Step::Line((3.5, -4.0))]
        );
    }

    #[test]
    fn every_drawing_of_the_logo_gives_a_shape() {
        let paths = [
            score::HEAD_PATH,
            score::SHINE_PATH,
            score::HAT_PATH,
            score::SKULL_PATH,
            score::SPARKLE_PATH,
        ];
        for path in paths
            .into_iter()
            .chain(score::FRONT_ARM_PATHS)
            .chain(score::BACK_ARM_PATHS)
        {
            let mesh = filled(path, Affine::IDENTITY);
            assert!(!mesh.is_empty() && mesh.len().is_multiple_of(3), "{path}");
        }
        assert!(!stroked(score::SMILE_PATH, 3.2, Affine::IDENTITY).is_empty());
        assert!(!stroked(score::HAT_BAND_PATH, 6.0, Affine::IDENTITY).is_empty());
    }

    #[test]
    fn the_play_button_is_its_triangle_and_its_round_stroke_without_overlap() {
        // Le triangle (28 × 32), son périmètre fois 5, et le disque que font ses trois coins.
        let sides = 32.0 + 2.0 * 28.0_f32.hypot(16.0);
        let wanted = 28.0 * 32.0 / 2.0 + sides * 5.0 + PI * 25.0;
        let ours = area(&plump(score::PLAY_PATH, 10.0));
        assert!((ours - wanted).abs() < 1.0, "{ours} au lieu de {wanted}");
    }

    #[test]
    fn a_ray_stops_on_the_side_or_on_the_rounded_corner() {
        let rect = Rect {
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 10.0,
            radius: 4.0,
        };
        assert!((reach(rect, (10.0, 5.0), (1.0, 0.0)) - 10.0).abs() < 1e-4);
        assert!((reach(rect, (10.0, 5.0), (0.0, -1.0)) - 5.0).abs() < 1e-4);
        let diagonal = 0.5_f32.sqrt();
        let at = reach(rect, (16.0, 6.0), (diagonal, diagonal));
        assert!((at - 4.0).abs() < 1e-4, "{at}");
    }
}
