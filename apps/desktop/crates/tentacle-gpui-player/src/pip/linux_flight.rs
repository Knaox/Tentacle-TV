//! Un ENVOL en cours de l'image prêtée (Linux) : son horloge et son cadre, image par image. Les
//! règles de place sont dans `flight.rs` ; le lecteur le fait avancer à chaque image de la fenêtre
//! PiP (`video/pip_flight.rs`). Même courbe et mêmes durées que macOS et Windows
//! (`geometry.rs` : 280 ms à l'aller, 220 ms au retour, ease-out cubique) ; un pas n'avance jamais
//! de plus de deux images à 60 Hz — après un trou du fil de l'interface, le mouvement REPREND où
//! il en était au lieu de sauter.
//!
//! Le tampon de mpv change de FORME d'une fenêtre à l'autre : dans le lecteur il porte ses bandes
//! noires (le ratio de la fenêtre), dans le PiP l'image seule. Pendant l'envol il ne change PAS —
//! celui du lecteur vole avec ses bandes, dans le cadre qui garde son IMAGE sur la trajectoire
//! (`flight::with_bars`), jamais une image écrasée ; l'échange se fait à l'arrêt, quand mpv a
//! vraiment rendu à sa nouvelle taille (`Swap`, `video/pip_swap.rs`).

use std::time::Instant;

use super::flight::with_bars;
use super::geometry::{MAX_STEP_MS, ease_out_cubic};
use super::rules::Box2;

/// Ce qui suit l'envol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterFlight {
    /// L'entrée : l'image est dans son cadre, la fenêtre PiP paraît autour.
    Land,
    /// Le retour : le lecteur reprend l'image.
    Restore,
}

/// Un ÉCHANGE de tampon en attente, l'image à l'arrêt : mpv doit rendre à `awaited` pixels de large
/// (son tampon change de forme — avec ou sans bandes noires) ; le cadre de l'image ne change
/// qu'une fois ce tampon-là rendu (`video/pip_swap.rs`).
#[derive(Clone, Copy, Debug)]
pub struct Swap {
    pub awaited: u32,
    pub since: Instant,
    pub after: AfterFlight,
    /// Retour au lecteur : le cadre du tampon À BANDES autour de l'image arrivée.
    pub shown: Option<Box2>,
    /// Le cadre est posé : il ne reste qu'à rendre l'image au lecteur.
    pub applied: bool,
    /// mpv a dit rendre à `awaited` : la position de l'image affichée à ce moment-là, et l'heure.
    /// Le tampon neuf n'arrive qu'avec l'image SUIVANTE du film (une période d'image plus tard).
    pub signalled: Option<(f64, Instant)>,
}

impl Swap {
    pub fn new(awaited: u32, after: AfterFlight, shown: Option<Box2>) -> Self {
        Self {
            awaited,
            since: Instant::now(),
            after,
            shown,
            applied: false,
            signalled: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// L'IMAGE (sans bandes), au départ et à l'arrivée — repère de la fenêtre PiP, en points.
    from: Box2,
    to: Box2,
    ms: f64,
    elapsed: f64,
    /// L'heure de l'image précédente ; `None` : pas encore parti.
    last: Option<Instant>,
    /// Le ratio de l'image, et celui du tampon qui vole quand il porte des bandes noires.
    aspect: f64,
    bars: Option<f64>,
    pub after: AfterFlight,
}

impl Flight {
    pub fn new(from: Box2, to: Box2, ms: f64, after: AfterFlight) -> Self {
        Self {
            from,
            to,
            ms,
            elapsed: 0.0,
            last: None,
            aspect: 0.0,
            bars: None,
            after,
        }
    }

    /// Le tampon qui vole est au ratio `buffer` : l'image, au ratio `aspect`, y est centrée entre
    /// ses bandes noires (le même ratio : l'image seule, rien à garder).
    pub fn with_buffer(mut self, aspect: f64, buffer: f64) -> Self {
        self.aspect = aspect;
        self.bars = (aspect > 0.0 && buffer > 0.0 && !same_shape(aspect, buffer)).then_some(buffer);
        self
    }

    /// Où l'image arrive.
    pub fn destination(&self) -> Box2 {
        self.to
    }

    /// L'arrivée a changé de place en plein vol (la fenêtre de l'application a changé de taille).
    pub fn aim(&mut self, to: Box2) {
        self.to = to;
    }

    pub fn started(&self) -> bool {
        self.last.is_some()
    }

    /// Le tampon qui vole porte des bandes noires.
    pub fn has_bars(&self) -> bool {
        self.bars.is_some()
    }

    /// Le cadre du TAMPON pour une image posée en `picture`.
    pub fn shown(&self, picture: &Box2) -> Box2 {
        match self.bars {
            Some(buffer) => with_bars(picture, self.aspect, buffer),
            None => *picture,
        }
    }

    /// La part du temps écoulée (0 à 1).
    fn part(&self) -> f64 {
        if self.ms > 0.0 {
            (self.elapsed / self.ms).min(1.0)
        } else {
            1.0
        }
    }

    /// Où en est l'image de son trajet (0 à 1).
    pub fn along(&self) -> f32 {
        ease_out_cubic(self.part()) as f32
    }

    /// Une image de plus : le cadre où poser le TAMPON, et `true` à l'arrivée.
    pub fn step(&mut self, now: Instant) -> (Box2, bool) {
        if let Some(last) = self.last {
            self.elapsed += (now.duration_since(last).as_secs_f64() * 1000.0).min(MAX_STEP_MS);
        }
        self.last = Some(now);
        let t = self.part();
        let e = ease_out_cubic(t);
        let lerp = |a: f64, b: f64| a + (b - a) * e;
        let picture = Box2 {
            x: lerp(self.from.x, self.to.x),
            y: lerp(self.from.y, self.to.y),
            width: lerp(self.from.width, self.to.width),
            height: lerp(self.from.height, self.to.height),
        };
        (self.shown(&picture), t >= 1.0)
    }
}

/// Deux ratios qui donnent la même image au point près (un tampon sans bandes visibles).
pub fn same_shape(a: f64, b: f64) -> bool {
    a > 0.0 && b > 0.0 && (a / b - 1.0).abs() < 0.004
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn boxed(x: f64, y: f64, width: f64, height: f64) -> Box2 {
        Box2 { x, y, width, height }
    }

    #[test]
    fn the_flight_starts_where_the_picture_was_and_lands_exactly() {
        let (from, to) = (boxed(-1384.0, -754.0, 1920.0, 1080.0), boxed(18.0, 18.0, 480.0, 270.0));
        let mut flight = Flight::new(from, to, 280.0, AfterFlight::Land);
        let t0 = Instant::now();
        assert!(!flight.started());
        // La première image est le départ, quel que soit le temps passé avant elle.
        assert_eq!(flight.step(t0), (from, false));
        assert!(flight.started());
        // À mi-temps, l'ease-out cubique a fait 87,5 % du chemin (pas de 16 ms, sans trou).
        let mut at = t0;
        let mut mid = from;
        for _ in 0..9 {
            at += Duration::from_millis(16);
            mid = flight.step(at).0;
        }
        assert!(mid.width < 1920.0 - 0.85 * (1920.0 - 480.0) && mid.width > 480.0);
        for _ in 0..12 {
            at += Duration::from_millis(16);
            flight.step(at);
        }
        assert_eq!(flight.step(at + Duration::from_millis(16)), (to, true));
    }

    #[test]
    fn a_stall_never_skips_more_than_two_frames() {
        let mut flight = Flight::new(
            boxed(0.0, 0.0, 1000.0, 500.0),
            boxed(0.0, 0.0, 500.0, 250.0),
            280.0,
            AfterFlight::Land,
        );
        let t0 = Instant::now();
        flight.step(t0);
        // 200 ms de trou : l'envol n'avance que de 34 ms (12 % du temps), il ne saute pas à la fin.
        let (after, done) = flight.step(t0 + Duration::from_millis(200));
        assert!(!done && after.width > 800.0);
    }

    #[test]
    fn the_player_buffer_flies_with_its_bars_and_its_picture_stays_on_the_path() {
        // Un film 2,39:1 : dans le lecteur, un tampon 16:9 avec ses bandes.
        let (from, to) = (boxed(0.0, 100.0, 956.0, 400.0), boxed(18.0, 18.0, 478.0, 200.0));
        let mut flight = Flight::new(from, to, 280.0, AfterFlight::Land).with_buffer(2.39, 16.0 / 9.0);
        assert!(flight.has_bars());
        let (shown, _) = flight.step(Instant::now());
        // Le tampon à bandes déborde de l'image, en haut et en bas, à parts égales.
        assert!((shown.width - 956.0).abs() < 1e-9 && (shown.height - 956.0 * 9.0 / 16.0).abs() < 1e-9);
        assert!((shown.y + shown.height / 2.0 - 300.0).abs() < 1e-9);
        // À l'arrivée aussi : l'image est dans son cadre, les bandes autour (l'échange les ôte).
        let landed = flight.shown(&to);
        assert!((landed.width - 478.0).abs() < 1e-9 && landed.height > 200.0);
    }

    #[test]
    fn a_buffer_of_the_picture_s_shape_has_no_bars() {
        let (from, to) = (boxed(0.0, 0.0, 1920.0, 1080.0), boxed(18.0, 18.0, 480.0, 270.0));
        // 16:9 dans une fenêtre 16:9 (au pixel près) : le tampon EST l'image.
        let flight = Flight::new(from, to, 280.0, AfterFlight::Land).with_buffer(16.0 / 9.0, 3840.0 / 2161.0);
        assert!(!flight.has_bars());
        assert_eq!(flight.shown(&to), to);
        assert!(same_shape(2.39, 2.3905) && !same_shape(2.39, 16.0 / 9.0) && !same_shape(0.0, 1.0));
    }
}
