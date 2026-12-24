//! LES RESSORTS : tout ce que la main touche se déplace par l'un d'eux. Un ressort n'a pas de durée : il va vers sa
//! cible, et quand elle change en route il y va DEPUIS OÙ IL EST, AVEC SA VITESSE. Rien n'attend la fin d'un
//! mouvement pour en commencer un autre.
//!
//! Une seule famille, nommée (jamais un ressort écrit à la main dans un écran) :
//!
//! | Jeton | Pour | Posé en |
//! |---|---|---|
//! | `VOYAGE` | une page s'ouvre depuis sa carte | ~400 ms |
//! | `RETURN` | elle se replie dans sa carte | ~340 ms |
//! | `GRAND` | les moments rares : le film s'ouvre, un profil s'ouvre | ~560 ms |
//! | `SLIDE` | un bloc glisse sous ce qui s'ouvre au-dessus de lui ; une feuille, une colonne qui s'ouvre | ~380 ms |
//! | `FLIGHT`, `FLIGHT_RISE` | une affiche vole à sa place dans sa grille : la largeur, et la hauteur (une courbe) | ~520 ms |
//! | `SHEET` | une feuille sort de son bouton, y rentre ; appelée au clavier, elle est courte | ~240 ms |
//! | `LEADS`, `TRAILS` | le bord d'attaque d'une pastille, et celui qui traîne : elle coule | 240, ~380 ms |
//! | `COUNTS` | un chiffre roule, une barre pousse : on ne le voit qu'une fois | ~600 ms |
//! | `BOUNCE`, `BURST` | le cœur, le signet, un visage dans son fauteuil : un vrai rebond ; ses éclats | ~420 ms |
//! | `PAINTS` | un ruban se peint, une seule fois | ~800 ms |
//! | `SOAR` | une réaction s'envole et s'éteint | ~1 s |
//! | `LEANS` | une carte se penche vers le pointeur, et se redresse | ~300 ms |
//! | `JOSTLE` | une carte bousculée par sa voisine qui s'ouvre | ~450 ms |
//! | `TOUCH` | un survol, un bouton, une carte sous le pointeur ; un souffle de rebond | ~200 ms |
//!
//! Les trois premiers dépassent leur but de moins de deux points sur toute la largeur d'une fenêtre : cela ne se voit
//! pas, et la fin ne traîne pas. Le pas d'une image est BORNÉ (`Clock`) : une image en retard fait durer le mouvement,
//! elle ne le fait jamais sauter.
use std::f32::consts::TAU;
use std::time::Instant;

/// Un ressort : `response`, le temps (secondes) d'une oscillation sans frein ; `damping`, le frein (1 : aucun rebond).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub response: f32,
    pub damping: f32,
}

pub const VOYAGE: Spring = Spring::new(0.42, 0.92);
pub const RETURN: Spring = Spring::new(0.36, 0.92);
pub const GRAND: Spring = Spring::new(0.56, 0.94);
pub const SLIDE: Spring = Spring::new(0.4, 0.94);
pub const FLIGHT: Spring = Spring::new(0.5, 0.82);
pub const FLIGHT_RISE: Spring = Spring::new(0.58, 0.86);
pub const SHEET: Spring = Spring::new(0.26, 0.9);
pub const LEADS: Spring = Spring::new(0.26, 0.92);
pub const TRAILS: Spring = Spring::new(0.42, 0.9);
pub const COUNTS: Spring = Spring::new(0.7, 0.9);
pub const BOUNCE: Spring = Spring::new(0.34, 0.5);
pub const BURST: Spring = Spring::new(0.55, 1.0);
pub const PAINTS: Spring = Spring::new(1.0, 1.0);
pub const SOAR: Spring = Spring::new(1.15, 1.0);
pub const LEANS: Spring = Spring::new(0.32, 0.72);
pub const JOSTLE: Spring = Spring::new(0.44, 0.55);
pub const TOUCH: Spring = Spring::new(0.24, 0.78);

impl Spring {
    pub const fn new(response: f32, damping: f32) -> Self {
        Self { response, damping }
    }
}

/// Une valeur portée par un ressort.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprung {
    pub value: f32,
    /// Par seconde.
    pub velocity: f32,
    pub target: f32,
}

impl Sprung {
    /// Posée, immobile.
    pub const fn at(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
            target: value,
        }
    }

    /// Immobile en `from`, en route vers `target`.
    pub const fn toward(from: f32, target: f32) -> Self {
        Self {
            value: from,
            velocity: 0.0,
            target,
        }
    }

    /// Avance de `dt` secondes : la solution EXACTE du ressort, donc le même mouvement à 30, 60 ou 120 images par
    /// seconde.
    pub fn step(&mut self, spring: Spring, dt: f32) {
        let omega = TAU / spring.response;
        let zeta = spring.damping.clamp(0.05, 1.0);
        let (from, speed) = (self.value - self.target, self.velocity);
        let decay = (-zeta * omega * dt).exp();
        let (value, velocity) = if zeta >= 0.9999 {
            let push = speed + omega * from;
            ((from + push * dt) * decay, (push - omega * (from + push * dt)) * decay)
        } else {
            let turn = omega * (1.0 - zeta * zeta).sqrt();
            let side = (speed + zeta * omega * from) / turn;
            let (sin, cos) = (turn * dt).sin_cos();
            let value = (from * cos + side * sin) * decay;
            let slope = (side * cos - from * sin) * turn * decay;
            (value, slope - zeta * omega * value)
        };
        self.value = self.target + value;
        self.velocity = velocity;
    }

    /// Arrivée, à `near` près, et presque immobile.
    pub fn rests(&self, near: f32) -> bool {
        (self.value - self.target).abs() <= near && self.velocity.abs() <= near * 20.0
    }

    /// Se pose sur sa cible.
    pub fn land(&mut self) {
        *self = Self::at(self.target);
    }
}

/// Le temps d'un mouvement, image par image.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    last: Option<Instant>,
}

/// Le pas de la PREMIÈRE image : l'image du geste bouge déjà.
const FIRST: f32 = 1.0 / 60.0;
/// Le plus long pas d'une image : au-delà (une page lente à se construire), le temps perdu est rendu au mouvement.
const LONGEST: f32 = 1.0 / 30.0;

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock {
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// Le pas de cette image, en secondes.
    pub fn tick(&mut self, now: Instant) -> f32 {
        let step = self.last.map_or(FIRST, |last| {
            now.saturating_duration_since(last).as_secs_f32().min(LONGEST)
        });
        self.last = Some(now);
        step / slowed()
    }
}

/// Banc : `TENTACLE_MOTION_SLOW=8`, tout mouvement huit fois plus lent (pour le regarder image par image).
pub fn slowed() -> f32 {
    use std::sync::OnceLock;
    static SLOW: OnceLock<f32> = OnceLock::new();
    if !crate::bench::enabled() {
        return 1.0;
    }
    *SLOW.get_or_init(|| {
        let asked = std::env::var("TENTACLE_MOTION_SLOW").ok();
        asked.and_then(|slow| slow.parse::<f32>().ok()).unwrap_or(1.0).max(1.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn run(mut value: Sprung, spring: Spring, seconds: f32, rate: f32) -> (Sprung, f32) {
        let mut furthest = value.value;
        for _ in 0..(seconds * rate).round() as usize {
            value.step(spring, 1.0 / rate);
            furthest = furthest.max(value.value);
        }
        (value, furthest)
    }

    #[test]
    fn a_spring_moves_the_same_at_every_frame_rate() {
        for spring in [VOYAGE, RETURN, GRAND, SLIDE, FLIGHT, TOUCH, Spring::new(0.4, 1.0)] {
            let start = Sprung::toward(0.0, 1.0);
            let (slow, _) = run(start, spring, 0.2, 30.0);
            let (fast, _) = run(start, spring, 0.2, 120.0);
            assert!((slow.value - fast.value).abs() < 1e-3, "{spring:?}");
            assert!((slow.velocity - fast.velocity).abs() < 1e-2, "{spring:?}");
        }
    }

    #[test]
    fn the_page_springs_settle_in_time_without_a_visible_bounce() {
        for (spring, by) in [(VOYAGE, 0.42), (RETURN, 0.36), (GRAND, 0.6)] {
            let (end, furthest) = run(Sprung::toward(0.0, 1.0), spring, by, 240.0);
            assert!((end.value - 1.0).abs() < 0.01, "{spring:?} : {}", end.value);
            // Sur 1 440 points : moins de deux points et demi au-delà du but.
            assert!(furthest < 1.0017, "{spring:?} : {furthest}");
        }
        let (_, furthest) = run(Sprung::toward(0.0, 1.0), TOUCH, 0.5, 240.0);
        assert!((1.01..1.05).contains(&furthest), "un souffle de rebond : {furthest}");
    }

    #[test]
    fn turned_around_it_leaves_from_where_it_is_with_its_speed() {
        let (mut moving, _) = run(Sprung::toward(0.0, 1.0), VOYAGE, 0.1, 120.0);
        let (at, speed) = (moving.value, moving.velocity);
        moving.target = 0.0;
        moving.step(VOYAGE, 1.0 / 240.0);
        assert!((moving.value - at).abs() < speed / 200.0, "aucun saut");
        assert!(moving.value > at, "elle finit son élan avant de revenir");
        let (back, _) = run(moving, VOYAGE, 0.6, 120.0);
        assert!(back.rests(0.005));
    }

    #[test]
    fn a_late_frame_slows_the_motion_instead_of_making_it_jump() {
        let mut clock = Clock::new();
        let start = Instant::now();
        assert_eq!(clock.tick(start), FIRST);
        assert!((clock.tick(start + Duration::from_millis(8)) - 0.008).abs() < 1e-4);
        assert_eq!(clock.tick(start + Duration::from_millis(108)), LONGEST);
    }
}
