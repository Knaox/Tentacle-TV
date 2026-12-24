//! UN VERRE PARAÎT, il ne surgit pas : pendant que sa page bouge, une surface porte son habit ; la page posée, le vrai
//! verre se fond par-dessus en 120 ms, et l'habit s'éteint dessous. Le fondu se fait dans le rendu (`SceneMarks`,
//! `glass_split/join.rs`) : la page n'est pas redessinée.
use std::cell::Cell;
use std::time::{Duration, Instant};

pub const APPEARS: Duration = Duration::from_millis(120);

/// Ce qu'on voit d'un verre qui paraît depuis cet instant, de 0 à 1.
fn seen(since: Instant, now: Instant) -> f32 {
    let t = now.saturating_duration_since(since).as_secs_f32() / APPEARS.as_secs_f32();
    let t = t.min(1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Ce qui reste d'un verre `elapsed` après que sa page a commencé à partir, s'il s'éteint en `within`.
pub fn leaves(elapsed: Duration, within: Duration) -> f32 {
    let t = (elapsed.as_secs_f32() / within.as_secs_f32()).min(1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Les verres d'une page (ou de la colonne), d'une image à l'autre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Appearing {
    /// Posés.
    #[default]
    There,
    /// Leur page bouge : ils attendent.
    Held,
    Since(Instant),
}

impl Appearing {
    /// Une image de plus : ce qu'on en voit. `moves` : leur page n'est pas encore posée.
    pub fn step(&mut self, moves: bool, now: Instant) -> f32 {
        if moves {
            *self = Self::Held;
            return 0.0;
        }
        if *self == Self::Held {
            *self = Self::Since(now);
        }
        let Self::Since(since) = *self else { return 1.0 };
        let seen = seen(since, now);
        if seen >= 1.0 {
            *self = Self::There;
        }
        seen
    }
}

thread_local! {
    /// Quand le verre retenu (`hold`) a été rendu.
    static RELEASED: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(super) fn release() {
    RELEASED.set(Some(Instant::now()));
}

/// Ce qu'on voit des verres rendus d'un coup à toute l'app (la fin de l'ouverture) ; 1 : posés.
pub(super) fn released() -> f32 {
    let Some(since) = RELEASED.get() else { return 1.0 };
    let seen = seen(since, Instant::now());
    if seen >= 1.0 {
        RELEASED.set(None);
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glass_waits_for_its_page_then_fades_in() {
        let (mut glass, start) = (Appearing::default(), Instant::now());
        let at = |ms: u64| start + Duration::from_millis(ms);
        assert_eq!(glass.step(false, at(0)), 1.0, "rien n'a bougé");
        assert_eq!(glass.step(true, at(8)), 0.0);
        assert_eq!(glass.step(false, at(100)), 0.0, "la page se pose : le fondu part de là");
        assert!((glass.step(false, at(160)) - 0.5).abs() < 1e-3);
        assert_eq!(glass.step(false, at(220)), 1.0);
        assert_eq!(glass, Appearing::There);
        let left = |ms: u64| leaves(Duration::from_millis(ms), Duration::from_millis(40));
        assert_eq!((left(0), left(40), left(90)), (1.0, 0.0, 0.0));
    }
}
