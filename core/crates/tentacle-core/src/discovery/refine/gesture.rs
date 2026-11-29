//! LE GESTE d'« Affiner » — portage à l'identique de `packages/api-client/src/swipe/swipeGesture.ts`,
//! prouvé par la parité (`core/parity/discovery/swipeGesture.cases.json`) : quel verdict un
//! glisser donne à son lâcher, la force de chaque tampon pendant le glisser, et où la carte jugée
//! s'en va. Commun au web, au bureau et au mobile ; l'écran ne fait que l'appliquer.

use serde::{Deserialize, Serialize};

use super::deck::SwipeVerdict;

/// Distance (px) au-delà de laquelle un lâcher juge la carte.
pub const DISTANCE_THRESHOLD: f64 = 110.0;
/// Vitesse (px/s) d'un « jet » qui juge avant la distance…
pub const VELOCITY_THRESHOLD: f64 = 650.0;
/// … pourvu que la carte ait bougé d'au moins ça.
pub const FLICK_MIN_DISTANCE: f64 = 20.0;
/// Le tampon commence à paraître à cette distance.
pub const STAMP_START: f64 = 24.0;

fn reached(along: f64, speed: f64) -> bool {
    along > DISTANCE_THRESHOLD || (speed > VELOCITY_THRESHOLD && along > FLICK_MIN_DISTANCE)
}

/// Un point (le déplacement d'une carte), en px.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DragPoint {
    pub x: f64,
    pub y: f64,
}

impl SwipeVerdict {
    /// Le verdict d'un glisser lâché (`verdictFromDrag`) : le grand axe décide ; `None` : la
    /// carte revient.
    pub fn from_drag(dx: f64, dy: f64, vx: f64, vy: f64) -> Option<Self> {
        if dy.abs() > dx.abs() {
            if reached(-dy, -vy) {
                return Some(Self::Superlike);
            }
            if reached(dy, vy) {
                return Some(Self::Skip);
            }
            return None;
        }
        if reached(dx, vx) {
            return Some(Self::Like);
        }
        if reached(-dx, -vx) {
            return Some(Self::Dislike);
        }
        None
    }

    /// La force (0 à 1) du tampon de ce verdict pendant le glisser (`stampStrength`).
    pub fn stamp_strength(self, dx: f64, dy: f64) -> f64 {
        let horizontal = dx.abs() >= dy.abs();
        let along = match (self, horizontal) {
            (Self::Like, true) => dx,
            (Self::Dislike, true) => -dx,
            (Self::Superlike, false) => -dy,
            (Self::Skip, false) => dy,
            _ => 0.0,
        };
        ((along - STAMP_START) / (DISTANCE_THRESHOLD - STAMP_START)).clamp(0.0, 1.0)
    }

    /// Où la carte jugée de ce verdict s'en va (`exit_target`).
    pub fn exit_from(self, width: f64, from: DragPoint) -> DragPoint {
        exit_target(Some(self), width, from)
    }
}

/// Où la carte jugée s'en va (`exitTarget`) : hors de la fenêtre (`width`), du côté du verdict,
/// depuis là où le glisser l'a laissée ; sans verdict, à sa place.
pub fn exit_target(verdict: Option<SwipeVerdict>, width: f64, from: DragPoint) -> DragPoint {
    let far = width.max(600.0) * 1.1;
    match verdict {
        Some(SwipeVerdict::Like) => DragPoint {
            x: far,
            y: from.y + 40.0,
        },
        Some(SwipeVerdict::Dislike) => DragPoint {
            x: -far,
            y: from.y + 40.0,
        },
        Some(SwipeVerdict::Superlike) => DragPoint { x: from.x, y: -far },
        Some(SwipeVerdict::Skip) => DragPoint {
            x: from.x,
            y: far * 0.6,
        },
        None => DragPoint::default(),
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::*;
    use crate::parity;

    #[derive(Serialize, Deserialize)]
    #[serde(tag = "fn", rename_all = "camelCase")]
    enum Input {
        VerdictFromDrag {
            dx: f64,
            dy: f64,
            vx: f64,
            vy: f64,
        },
        StampStrength {
            verdict: SwipeVerdict,
            dx: f64,
            dy: f64,
        },
        ExitTarget {
            verdict: Option<SwipeVerdict>,
            width: f64,
            from: DragPoint,
        },
    }

    #[test]
    fn the_gesture_says_what_the_old_one_said() {
        for case in parity::load::<Input, serde_json::Value>("discovery/swipeGesture.cases.json") {
            let name = &case.name;
            match case.input {
                Input::VerdictFromDrag { dx, dy, vx, vy } => {
                    let expected: Option<SwipeVerdict> = serde_json::from_value(case.expected).unwrap();
                    assert_eq!(SwipeVerdict::from_drag(dx, dy, vx, vy), expected, "{name}");
                }
                Input::StampStrength { verdict, dx, dy } => {
                    let expected: f64 = serde_json::from_value(case.expected).unwrap();
                    assert!((verdict.stamp_strength(dx, dy) - expected).abs() < 1e-12, "{name}");
                }
                Input::ExitTarget { verdict, width, from } => {
                    let expected: DragPoint = serde_json::from_value(case.expected).unwrap();
                    assert_eq!(exit_target(verdict, width, from), expected, "{name}");
                }
            }
        }
    }
}
