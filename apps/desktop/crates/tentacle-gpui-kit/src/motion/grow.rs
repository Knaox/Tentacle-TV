//! DES BARRES POUSSENT de zéro à leur longueur la première fois qu'on les voit, l'une après l'autre, et de l'une à l'autre
//! quand leurs valeurs changent. Leurs coins restent ronds : ce sont les bords des aplats qui avancent (`Pose::edges`),
//! rien ne se recompose.
//!
//! Toute la liste part d'un coup, quand elle entre à l'écran : une barre qui guetterait seule ferait reconstruire sa
//! page à chaque cran de défilement.
use std::time::Duration;

use gpui::{App, IntoElement, SharedString, Window};

use super::mover::{self, Go, Mover, Pose, mover};
use super::seen::{Seen, seen};
use super::spring::{COUNTS, slowed};

/// Le retard de chaque barre sur celle du dessus.
const STEP: Duration = Duration::from_millis(38);

fn key(list: &str, rank: usize) -> u64 {
    mover::key(("growing", list, rank))
}

/// La barre de rang `rank` de la liste `list`, posée à sa longueur : elle pousse vers la droite.
pub fn bar(list: &str, rank: usize, bar: impl IntoElement) -> Mover {
    mover(key(list, rank), bar)
}

/// La liste entière et les longueurs de ses barres, dans l'ordre.
pub fn growing(list: impl Into<SharedString>, lengths: Vec<f32>, whole: impl IntoElement) -> Seen<Vec<f32>> {
    let list: SharedString = list.into();
    let play = {
        let list = list.clone();
        move |before: Option<&Vec<f32>>, now: &Vec<f32>, window: &mut Window, cx: &mut App| {
            for (rank, length) in now.iter().enumerate() {
                let was = before.and_then(|before| before.get(rank).copied());
                let from = Pose {
                    edges: [0.0, hidden(was, *length), 0.0, 0.0],
                    ..Pose::REST
                };
                let delay = STEP.mul_f32(rank.min(12) as f32 * slowed());
                mover::leave_from(key(&list, rank), from, Go::with(COUNTS).after(delay), window, cx);
            }
        }
    };
    seen(list, lengths, whole, play)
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
