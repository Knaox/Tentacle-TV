//! LA COLONNE CHANGE DE TEINTE, elle ne saute pas. Pendant un voyage (`shell/voyage`), les couleurs de l'app sont celles
//! de la page d'arrivée d'emblée (`theme::live::finish`) : c'est l'image qui s'ouvre qui les répand. Mais la colonne, elle,
//! ne bouge pas : elle passait du violet au brun en une image. Sa plaque rejoint donc sa nouvelle couleur depuis celle
//! qu'on voyait. Elle seule se redessine, le temps que ça dure.
use std::cell::RefCell;
use std::time::{Duration, Instant};

use gpui::{Rgba, Window};

use super::{Plate, field};
use crate::{device, theme};

const EASES: Duration = Duration::from_millis(320);
/// Un écart plus petit suit tout seul : un passage de couleurs, un défilement.
const JUMP: f32 = 8.0 / 255.0;

impl Plate {
    pub(crate) fn easing(self, eases: bool) -> Self {
        Self { eases, ..self }
    }

    /// Ces couleurs, ou celles qui y mènent.
    pub(super) fn eased(&self, colors: Vec<Rgba>, under: bool, window: &mut Window) -> Vec<Rgba> {
        if !self.eases {
            return colors;
        }
        let (colors, moving) = step(colors, under);
        if moving {
            window.request_animation_frame();
        }
        colors
    }
}

#[derive(Default)]
struct Shown {
    /// Ce qu'on voyait, ce qu'on visait.
    seen: Vec<Rgba>,
    aimed: Vec<Rgba>,
    from: Vec<Rgba>,
    since: Option<Instant>,
}

thread_local! {
    /// L'habit, puis ce qui est sous le vrai verre : deux teintes, une seule colonne.
    static SHOWN: RefCell<[Shown; 2]> = RefCell::default();
}

fn apart(a: &[Rgba], b: &[Rgba]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a.r - b.r).abs().max((a.g - b.g).abs()).max((a.b - b.b).abs()))
        .fold(0.0, f32::max)
}

impl Shown {
    /// Les couleurs à peindre à cet instant ; vrai tant qu'elles changent.
    fn step(&mut self, wanted: Vec<Rgba>, still: bool, now: Instant) -> (Vec<Rgba>, bool) {
        let known = self.seen.len() == wanted.len() && !still;
        if !known {
            self.since = None;
        } else if apart(&self.aimed, &wanted) > JUMP {
            self.from = std::mem::take(&mut self.seen);
            self.since = Some(now);
        }
        let t = self.since.map_or(1.0, |since| {
            now.saturating_duration_since(since).as_secs_f32() / EASES.as_secs_f32()
        });
        let seen = if t < 1.0 {
            let t = (theme::ease_out_css())(t);
            let mix = |(from, to): (&Rgba, &Rgba)| field::toward(*from, *to, t);
            self.from.iter().zip(&wanted).map(mix).collect()
        } else {
            self.since = None;
            wanted.clone()
        };
        self.aimed = wanted;
        self.seen.clone_from(&seen);
        (seen, t < 1.0)
    }
}

/// `under` : ce qui est sous le vrai verre.
fn step(wanted: Vec<Rgba>, under: bool) -> (Vec<Rgba>, bool) {
    let still = device::reduced_motion();
    SHOWN.with_borrow_mut(|shown| shown[usize::from(under)].step(wanted, still, Instant::now()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(level: f32) -> Vec<Rgba> {
        vec![
            Rgba {
                r: level,
                g: level,
                b: level,
                a: 1.0
            };
            3
        ]
    }

    #[test]
    fn a_jump_is_eased_a_small_step_is_not() {
        let (mut shown, start) = (Shown::default(), Instant::now());
        let at = |ms: u64| start + Duration::from_millis(ms);
        assert_eq!(shown.step(grey(0.2), false, at(0)), (grey(0.2), false), "la première");
        assert_eq!(shown.step(grey(0.21), false, at(8)), (grey(0.21), false));
        let (first, moving) = shown.step(grey(0.8), false, at(16));
        assert!(moving && first[0].r < 0.25, "elle part de ce qu'on voyait");
        let (half, _) = shown.step(grey(0.8), false, at(120));
        assert!(half[0].r > 0.4 && half[0].r < 0.8);
        assert_eq!(shown.step(grey(0.8), false, at(400)), (grey(0.8), false));
        assert_eq!(
            shown.step(grey(0.1), true, at(410)),
            (grey(0.1), false),
            "mouvement réduit"
        );
    }
}
