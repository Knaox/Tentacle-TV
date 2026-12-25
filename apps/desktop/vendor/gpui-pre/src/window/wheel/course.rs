//! La physique de la molette qui glisse (`wheel.rs`) : pure, sans rien de GPUI. Ses essais se jouent seuls :
//! `rustc --edition 2024 --test course.rs`.
use std::time::{Duration, Instant};

/// Un cran, en lignes : `SCROLL_LINES` des plateformes, le réglage d'office de Windows.
const NOTCH: f32 = 3.0;
/// La raideur (par seconde) d'un cran entier : la moitié de la course en 46 ms, 95 % en 135.
const NOTCH_STIFFNESS: f32 = 32.0;
/// Celle d'une fraction de cran (une molette haute résolution, qui en envoie déjà beaucoup) : elle colle à la main.
const FRACTION_STIFFNESS: f32 = 60.0;
/// La part de la vitesse donnée d'emblée : la première image bouge déjà de deux ou trois points.
const KICK: f32 = 0.15;
/// Il reste moins d'un demi-pixel d'un écran à l'échelle 2 (en lignes) : arrivé.
const SETTLED: f32 = 0.006;
/// La première image d'une course vaut au moins ça : le cran vient d'arriver, elle ne montrerait rien.
const FIRST_FRAME: Duration = Duration::from_millis(4);

/// Un axe : ce qu'il reste à parcourir (en lignes, signé) et la vitesse vers l'arrivée (lignes par seconde).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Axis {
    left: f32,
    speed: f32,
}

impl Axis {
    /// Des lignes de plus. À contresens, l'élan s'annule tout de suite.
    fn push(&mut self, lines: f32, stiffness: f32) {
        if self.left * lines < 0.0 {
            *self = Self::default();
        }
        self.left += lines;
        self.speed += lines * stiffness * KICK;
    }

    /// Avance de `seconds` et rend le chemin fait. La solution exacte du ressort : la même course à 60 comme à 240 Hz.
    fn advance(&mut self, seconds: f32, stiffness: f32) -> f32 {
        if self.left == 0.0 {
            return 0.0;
        }
        let before = self.left;
        // Plus vite, il dépasserait : la raideur a pu baisser depuis (un cran entier après des fractions).
        let limit = stiffness * before.abs();
        let speed = self.speed.clamp(-limit, limit);
        let slack = stiffness * before - speed;
        let fade = (-stiffness * seconds).exp();
        self.left = (before + slack * seconds) * fade;
        self.speed = (speed + stiffness * slack * seconds) * fade;
        if self.left.abs() < SETTLED {
            *self = Self::default();
        }
        before - self.left
    }
}

/// La course des crans, sur les deux axes, en lignes.
#[derive(Debug, Default)]
pub(crate) struct Course {
    x: Axis,
    y: Axis,
    stiffness: f32,
    clock: Option<Instant>,
}

impl Course {
    pub(crate) fn push(&mut self, (x, y): (f32, f32), now: Instant) {
        // Le tiers d'un cran fait un cran : un système réglé pour défiler lentement n'en envoie pas de plus grand.
        let whole = x.abs().max(y.abs()) >= NOTCH / 3.0;
        self.stiffness = if whole { NOTCH_STIFFNESS } else { FRACTION_STIFFNESS };
        self.x.push(x, self.stiffness);
        self.y.push(y, self.stiffness);
        self.clock.get_or_insert(now - FIRST_FRAME);
    }

    /// Le chemin fait depuis l'image d'avant, en lignes.
    pub(crate) fn advance(&mut self, now: Instant) -> (f32, f32) {
        let last = self.clock.replace(now).unwrap_or(now);
        let seconds = now.saturating_duration_since(last).as_secs_f32();
        let step = (self.x.advance(seconds, self.stiffness), self.y.advance(seconds, self.stiffness));
        if !self.moving() {
            self.clock = None;
        }
        step
    }

    pub(crate) fn moving(&self) -> bool {
        self.x.left != 0.0 || self.y.left != 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME_240: Duration = Duration::from_micros(4_167);
    const FRAME_60: Duration = Duration::from_micros(16_667);

    fn notch(course: &mut Course, notches: f32, now: Instant) {
        course.push((0.0, notches * NOTCH), now);
    }

    /// Laisse courir jusqu'à l'arrêt : chaque pas, en lignes.
    fn run(course: &mut Course, now: &mut Instant, frame: Duration) -> Vec<f32> {
        let mut steps = Vec::new();
        while course.moving() {
            *now += frame;
            steps.push(course.advance(*now).1);
            assert!(steps.len() < 1_000, "la course ne finit pas");
        }
        steps
    }

    #[test]
    fn a_notch_travels_its_whole_way_and_never_overshoots() {
        for frame in [FRAME_60, Duration::from_micros(8_333), FRAME_240] {
            let (mut course, mut now) = (Course::default(), Instant::now());
            notch(&mut course, -1.0, now);
            let steps = run(&mut course, &mut now, frame);
            assert!((steps.iter().sum::<f32>() + NOTCH).abs() < 1e-3);
            assert!(steps.iter().all(|step| *step <= 0.0), "elle ne revient jamais en arrière : {steps:?}");
            let told = steps.len() as f32 * frame.as_secs_f32();
            assert!((0.12..0.30).contains(&told), "arrivée en {told} s");
        }
    }

    #[test]
    fn the_same_course_at_every_refresh_rate() {
        let place = |frame: Duration, frames: u32| {
            let (mut course, start) = (Course::default(), Instant::now());
            notch(&mut course, 1.0, start);
            (1..=frames).map(|ix| course.advance(start + frame * ix).1).sum::<f32>()
        };
        assert!((place(FRAME_240, 12) - place(FRAME_240 * 4, 3)).abs() < 0.01);
    }

    #[test]
    fn the_first_frame_already_moves() {
        let (mut course, now) = (Course::default(), Instant::now());
        notch(&mut course, 1.0, now);
        // Un cran vaut une centaine de points : l'image qui suit en a fait deux au moins.
        assert!(course.advance(now + Duration::from_micros(300)).1 > 0.02 * NOTCH);
    }

    #[test]
    fn a_second_notch_adds_up_without_a_jolt() {
        let (mut course, mut now) = (Course::default(), Instant::now());
        notch(&mut course, 1.0, now);
        let mut before = 0.0;
        for _ in 0..14 {
            now += FRAME_240;
            before = course.advance(now).1;
        }
        notch(&mut course, 1.0, now);
        now += FRAME_240;
        let after = course.advance(now).1;
        assert!(after > before, "le second cran relance : {before} → {after}");
        assert!(after < before * 1.8, "sans à-coup : {before} → {after}");
    }

    #[test]
    fn the_opposite_way_starts_at_once() {
        let (mut course, mut now) = (Course::default(), Instant::now());
        for _ in 0..5 {
            notch(&mut course, -1.0, now);
            now += FRAME_240;
            course.advance(now);
        }
        notch(&mut course, 1.0, now);
        let steps = run(&mut course, &mut now, FRAME_240);
        assert!(steps.iter().all(|step| *step >= 0.0), "plus rien de l'élan d'avant : {steps:?}");
        assert!((steps.iter().sum::<f32>() - NOTCH).abs() < 1e-3);
    }

    #[test]
    fn a_fine_wheel_sticks_to_the_hand() {
        let half = |lines: f32| {
            let (mut course, start) = (Course::default(), Instant::now());
            course.push((0.0, lines), start);
            let (mut done, mut frames) = (0.0, 0);
            while done < lines / 2.0 {
                frames += 1;
                done += course.advance(start + FRAME_240 * frames).1;
            }
            frames
        };
        // Un huitième de cran : à mi-course en 25 ms au plus ; un cran entier prend son temps.
        assert!(half(NOTCH / 8.0) <= 6);
        assert!(half(NOTCH) >= 9);
    }

    #[test]
    fn a_whole_notch_after_fine_ones_never_overshoots() {
        let (mut course, mut now) = (Course::default(), Instant::now());
        for _ in 0..8 {
            course.push((0.0, NOTCH / 8.0), now);
            now += FRAME_240;
            course.advance(now);
        }
        notch(&mut course, 1.0, now);
        assert!(run(&mut course, &mut now, FRAME_240).iter().all(|step| *step >= 0.0));
    }

    #[test]
    fn a_frame_that_never_came_ends_the_course_at_its_place() {
        let (mut course, now) = (Course::default(), Instant::now());
        notch(&mut course, 2.0, now);
        // Fenêtre cachée cinq secondes : la page est où elle devait être, sans course de rattrapage.
        assert_eq!(course.advance(now + Duration::from_secs(5)).1, 2.0 * NOTCH);
        assert!(!course.moving());
    }
}
