//! LIRE LES TABLEAUX de `score.rs` — le jumeau de `sampleValue` / `loopValue` / `partStyleAt` du mobile : une
//! interpolation entre deux échantillons, jamais une courbe recalculée. Repère du logo, 240 × 240 unités. PUR, testé.
use super::score::STEP;

/// Un rectangle arrondi du logo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
}

/// Un disque ou une ellipse du dessin.
pub(super) struct Circle {
    pub x: f32,
    pub y: f32,
    pub rx: f32,
    pub ry: f32,
}

/// Une couleur d'un dégradé (`0xRRGGBBAA`).
pub(super) struct Stop {
    pub at: f32,
    pub color: u32,
}

/// Un dégradé du logo, de `from` à `to`.
pub(super) struct Fill {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub stops: &'static [Stop],
}

/// Une fonction de la transformation d'une pièce : déplacements en unités, rotation en degrés.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Move {
    X,
    Y,
    Rotate,
    Scale,
    ScaleY,
}

/// La piste d'une pièce : ses fonctions dans l'ordre où elles s'appliquent (la première dehors), et son opacité.
pub(super) struct Track {
    pub pivot: (f32, f32),
    pub moves: &'static [(Move, &'static [f32])],
    pub opacity: &'static [f32],
}

/// Une boucle de l'attente : une mesure échantillonnée, qui se répète après son délai.
pub(super) struct Loop {
    pub pivot: (f32, f32),
    pub moves: &'static [(Move, &'static [f32])],
    pub opacity: &'static [f32],
    pub count: usize,
    pub period: f32,
    pub delay: f32,
    /// L'opacité avant le délai.
    pub base: f32,
}

/// Une transformation du plan : `(x, y)` → `(a·x + c·y + e, b·x + d·y + f)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Affine {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

impl Affine {
    pub(super) const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        e: 0.0,
        f: 0.0,
    };

    pub(super) const fn shift(x: f32, y: f32) -> Self {
        Self {
            e: x,
            f: y,
            ..Self::IDENTITY
        }
    }

    pub(super) const fn scale(x: f32, y: f32) -> Self {
        Self {
            a: x,
            d: y,
            ..Self::IDENTITY
        }
    }

    pub(super) fn turn(degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self {
            a: cos,
            b: sin,
            c: -sin,
            d: cos,
            ..Self::IDENTITY
        }
    }

    /// `self` DEHORS, `inner` d'abord.
    pub(super) fn then(self, inner: Self) -> Self {
        Self {
            a: self.a * inner.a + self.c * inner.b,
            b: self.b * inner.a + self.d * inner.b,
            c: self.a * inner.c + self.c * inner.d,
            d: self.b * inner.c + self.d * inner.d,
            e: self.a * inner.e + self.c * inner.f + self.e,
            f: self.b * inner.e + self.d * inner.f + self.f,
        }
    }

    pub(super) fn apply(self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }

    /// La même, autour d'un point.
    pub(super) fn around(self, (x, y): (f32, f32)) -> Self {
        Self::shift(x, y).then(self).then(Self::shift(-x, -y))
    }
}

/// La valeur d'un canal à `t` ; après sa dernière valeur, elle tient.
pub(super) fn sample(values: &[f32], step: f32, t: f32) -> f32 {
    let last = values.len() - 1;
    let position = (t / step).clamp(0.0, last as f32);
    let index = position as usize;
    let from = values[index];
    let to = values[last.min(index + 1)];
    from + (to - from) * (position - index as f32)
}

/// La valeur d'un tableau de la chorégraphie à `t` ms.
pub(super) fn at(values: &[f32], t: f32) -> f32 {
    sample(values, STEP, t)
}

fn placed(moves: &[(Move, &[f32])], pivot: (f32, f32), read: impl Fn(&[f32], f32) -> f32) -> Affine {
    moves
        .iter()
        .fold(Affine::IDENTITY, |whole, (kind, values)| {
            whole.then(match kind {
                Move::X => Affine::shift(read(values, 0.0), 0.0),
                Move::Y => Affine::shift(0.0, read(values, 0.0)),
                Move::Rotate => Affine::turn(read(values, 0.0)),
                Move::Scale => {
                    let scale = read(values, 1.0);
                    Affine::scale(scale, scale)
                }
                Move::ScaleY => Affine::scale(1.0, read(values, 1.0)),
            })
        })
        .around(pivot)
}

impl Track {
    /// Où est la pièce à `t` ms, et son opacité.
    pub(super) fn pose(&self, t: f32) -> (Affine, f32) {
        (
            placed(self.moves, self.pivot, |values, _| at(values, t)),
            at(self.opacity, t),
        )
    }
}

impl Loop {
    fn value(&self, values: &[f32], idle: f32, before: f32) -> f32 {
        let local = idle - self.delay;
        if local < 0.0 {
            return before;
        }
        sample(values, self.period / (self.count - 1) as f32, local % self.period)
    }

    /// La pose de la boucle, `idle` ms après le début de l'attente ; `weight` : 1, elle joue ; 0, elle est au repos.
    pub(super) fn pose(&self, idle: f32, weight: f32) -> (Affine, f32) {
        let eased = |values: &[f32], rest: f32| rest + (self.value(values, idle, rest) - rest) * weight;
        (placed(self.moves, self.pivot, eased), eased(self.opacity, self.base))
    }
}

#[cfg(test)]
mod tests {
    use super::super::score;
    use super::*;

    fn near(a: (f32, f32), b: (f32, f32)) {
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3, "{a:?} ≠ {b:?}");
    }

    #[test]
    fn a_channel_is_read_between_its_samples_and_holds_its_ends() {
        let values = [0.0, 10.0, 20.0];
        assert_eq!(sample(&values, 10.0, -5.0), 0.0);
        assert_eq!(sample(&values, 10.0, 5.0), 5.0);
        assert_eq!(sample(&values, 10.0, 15.0), 15.0);
        assert_eq!(sample(&values, 10.0, 900.0), 20.0);
    }

    #[test]
    fn a_pose_turns_around_its_pivot_in_the_order_of_its_moves() {
        let track = Track {
            pivot: (10.0, 10.0),
            moves: &[(Move::Rotate, &[90.0]), (Move::Scale, &[2.0])],
            opacity: &[1.0],
        };
        let (pose, _) = track.pose(0.0);
        near(pose.apply((10.0, 10.0)), (10.0, 10.0));
        near(pose.apply((11.0, 10.0)), (10.0, 12.0));
        // « rotate, x » : le déplacement se fait dans le repère TOURNÉ.
        let track = Track {
            pivot: (0.0, 0.0),
            moves: &[(Move::Rotate, &[90.0]), (Move::X, &[5.0])],
            opacity: &[1.0],
        };
        near(track.pose(0.0).0.apply((0.0, 0.0)), (0.0, 5.0));
    }

    #[test]
    fn every_piece_ends_where_the_logo_is_drawn_before_the_press() {
        for track in [
            &score::BODY,
            &score::BACK_ARM_0,
            &score::BACK_ARM_1,
            &score::FRONT_ARM_0,
            &score::FRONT_ARM_1,
            &score::HAT,
        ] {
            let (pose, opacity) = track.pose(score::HOLD_AT);
            near(pose.apply((90.0, 140.0)), (90.0, 140.0));
            assert_eq!(opacity, 1.0);
        }
    }

    #[test]
    fn a_loop_waits_for_its_delay_then_repeats() {
        let blink = &score::HOLD_EYE_0;
        near(blink.pose(0.0, 1.0).0.apply((99.0, 90.0)), (99.0, 90.0));
        let closed = blink.delay + blink.period * 0.94;
        let (pose, _) = blink.pose(closed, 1.0);
        assert!(pose.d < 0.2, "l'œil se ferme : {}", pose.d);
        assert!((blink.pose(closed + blink.period, 1.0).0.d - pose.d).abs() < 1e-2);
        assert_eq!(blink.pose(closed, 0.0).0.d, 1.0);
        assert_eq!(score::HOLD_RING.pose(0.0, 1.0).1, score::HOLD_RING.base);
    }
}
