//! UN NOMBRE QUI COMPTE : ses chiffres sont des rouleaux, comme un compteur. La première fois qu'on le voit, chacun
//! roule de zéro à sa place, de gauche à droite ; une autre valeur, et ils roulent de l'une à l'autre. Rien ne se
//! recompose : chaque rouleau est posé à son chiffre, seule sa place montrée bouge (`motion::mover`).
//!
//! ```ignore
//! rolling("stats.total", "328 heures", theme::title(TitleSize::D0, window))
//! ```
use std::time::Duration;

use gpui::{Div, ElementId, IntoElement, ParentElement, SharedString, Styled, div};

use crate::motion::mover::{self, Go, Pose, mover};
use crate::motion::seen::seen;
use crate::motion::spring::{COUNTS, slowed};
use crate::theme::{TextScale, TextScaleExt};

/// Le retard d'un rouleau sur son voisin de gauche.
const STEP: Duration = Duration::from_millis(55);

/// Les chiffres d'un texte, du premier au dernier. PUR.
fn digits(text: &str) -> Vec<usize> {
    text.chars()
        .filter_map(|c| c.to_digit(10))
        .map(|digit| digit as usize)
        .collect()
}

/// De combien de crans chaque rouleau part, le nombre d'avant calé à droite ; de zéro la première fois. PUR.
fn turns(before: Option<&[usize]>, now: &[usize]) -> Vec<f32> {
    let before = before.unwrap_or_default();
    let turn = |(at, digit): (usize, &usize)| {
        let from_end = now.len() - at;
        let was = before.len().checked_sub(from_end).map_or(0, |at| before[at]);
        *digit as f32 - was as f32
    };
    now.iter().enumerate().map(turn).collect()
}

fn reel(key: u64, digit: usize, scale: TextScale) -> Div {
    let line = scale.line_height;
    let sign = |digit: usize| {
        div()
            .h(line)
            .w_full()
            .flex()
            .justify_center()
            .child(SharedString::from(digit.to_string()))
    };
    let all = div()
        .absolute()
        .left_0()
        .right_0()
        .top(-line * digit as f32)
        .children((0..10).map(sign));
    div()
        .relative()
        .flex_none()
        .h(line)
        .overflow_hidden()
        // Sa largeur est celle de son chiffre.
        .child(div().invisible().child(SharedString::from(digit.to_string())))
        .child(mover(key, all))
}

/// `text` à cette échelle, ses chiffres en rouleaux.
pub fn rolling(id: impl Into<ElementId>, text: impl Into<SharedString>, scale: TextScale) -> impl IntoElement {
    let (id, text) = (id.into(), text.into());
    let place = mover::key(("rolling", format!("{id:?}")));
    let now = digits(&text);
    // Compté depuis la fin : « 98 » puis « 128 », les unités restent les unités.
    let key = move |from_end: usize| mover::key((place, from_end));
    let mut row = div().flex().text_scale(scale).whitespace_nowrap();
    let (mut rank, mut words) = (0, String::new());
    for sign in text.chars() {
        let Some(digit) = sign.to_digit(10) else {
            words.push(sign);
            continue;
        };
        if !words.is_empty() {
            row = row.child(SharedString::from(std::mem::take(&mut words)));
        }
        row = row.child(reel(key(now.len() - rank), digit as usize, scale));
        rank += 1;
    }
    if !words.is_empty() {
        row = row.child(SharedString::from(words));
    }
    let line = f32::from(scale.line_height);
    seen(id, now, row, move |before, now, window, cx| {
        for (at, turn) in turns(before.map(Vec::as_slice), now).into_iter().enumerate() {
            let delay = STEP.mul_f32(at as f32 * slowed());
            let from = Pose {
                opacity: if before.is_some() { 1.0 } else { 0.0 },
                ..Pose::at(0.0, turn * line)
            };
            mover::leave_from(key(now.len() - at), from, Go::with(COUNTS).after(delay), window, cx);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{digits, turns};

    #[test]
    fn each_reel_rolls_from_where_it_was() {
        let now = digits("12 345 heures");
        assert_eq!(now, [1, 2, 3, 4, 5]);
        assert_eq!(
            turns(None, &now),
            [1.0, 2.0, 3.0, 4.0, 5.0],
            "la première fois, de zéro"
        );
        assert_eq!(turns(Some(&digits("98")), &digits("128")), [1.0, -7.0, 0.0]);
        assert_eq!(turns(Some(&digits("1 204")), &digits("99")), [9.0, 5.0]);
        assert!(turns(None, &[]).is_empty());
    }
}
