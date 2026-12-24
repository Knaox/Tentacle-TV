//! UNE BARRE POUSSE de zéro à sa longueur la première fois qu'on la voit, et de l'une à l'autre quand sa valeur change.
//! Ses coins restent ronds : ce sont les bords de l'aplat qui avancent (`Pose::edges`), rien ne se recompose.
use std::time::Duration;

use gpui::{App, ElementId, IntoElement, Window};

use super::mover::{self, Go, Pose, mover};
use super::seen::seen;
use super::spring::{COUNTS, slowed};

/// Le retard de chaque barre sur celle du dessus (ou de gauche).
const STEP: Duration = Duration::from_millis(38);

/// Vers où elle pousse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Right,
    Up,
}

/// La barre `bar`, posée à sa longueur `value` ; `rank` : son rang dans la liste.
pub fn growing(id: impl Into<ElementId>, value: f32, way: Way, rank: usize, bar: impl IntoElement) -> impl IntoElement {
    let id = id.into();
    let key = mover::key(("growing", format!("{id:?}")));
    let play = move |before: Option<&f32>, now: &f32, window: &mut Window, cx: &mut App| {
        let hidden = hidden(before.copied(), *now);
        let mut edges = [0.0; 4];
        edges[if way == Way::Right { 1 } else { 0 }] = hidden;
        let from = Pose { edges, ..Pose::REST };
        let delay = STEP.mul_f32(rank.min(12) as f32 * slowed());
        mover::leave_from(key, from, Go::with(COUNTS).after(delay), window, cx);
    };
    seen(id, value, mover(key, bar), play)
}

/// La part de la barre neuve qui manque pour qu'elle ait sa longueur d'avant (négatif : elle était plus longue). PUR.
fn hidden(before: Option<f32>, now: f32) -> f32 {
    if now <= 0.0 {
        0.0
    } else {
        1.0 - before.unwrap_or(0.0) / now
    }
}

#[cfg(test)]
mod tests {
    use super::hidden;

    #[test]
    fn it_starts_as_long_as_it_was() {
        assert_eq!(hidden(None, 0.8), 1.0);
        assert_eq!(hidden(Some(0.4), 0.8), 0.5);
        assert_eq!(hidden(Some(0.8), 0.4), -1.0);
        assert_eq!(hidden(Some(0.8), 0.0), 0.0);
    }
}
