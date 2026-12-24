//! LE DÉROULÉ d'une attente : ce qui paraît, et quand. PUR, à l'horloge près.
//!
//! - avant `QUIET`, rien que l'image : une lecture prête passe directement de l'une à l'autre ;
//! - puis le titre et la barre, qui se remplit jusqu'où l'on en est VRAIMENT (`Step`) ; entre deux étapes elle
//!   n'avance pas, une lueur respire devant ;
//! - après `TELL`, une phrase ; après `HELP`, ce qu'on peut faire ;
//! - la première image montrée, l'image fixe se range dans le cadre de la vidéo et se fond sur elle.

use std::time::{Duration, Instant};

use tentacle_gpui_kit::motion::spring::{Clock, Spring, Sprung};

pub(crate) const QUIET: Duration = Duration::from_millis(400);
const TELL: Duration = Duration::from_secs(3);
const HELP: Duration = Duration::from_secs(10);
/// Les mots paraissent, puis s'en vont (secondes).
const WORDS_IN: f32 = 0.28;
const WORDS_OUT: f32 = 0.16;
/// L'image fixe se fond sur la vidéo ; plus vite quand rien d'autre n'a paru.
const UNVEIL: f32 = 0.52;
const QUICK_UNVEIL: f32 = 0.26;
/// La barre suit ce qui se charge, sans rebond.
const BRUSH: Spring = Spring::new(0.7, 1.0);
/// Un souffle de la lueur (secondes).
const BREATH: f32 = 2.2;

/// Où en est l'ouverture d'une lecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Step {
    /// On demande le titre au serveur.
    Asking,
    /// Le titre est là ; le flux se négocie.
    Known,
    /// Le flux est au lecteur : le serveur le prépare, ou la connexion s'ouvre.
    Agreed,
    /// Le fichier est ouvert.
    Open,
    /// L'image est décrite : elle se décode.
    Decoded,
    /// La première image est à l'écran.
    Shown,
}

impl Step {
    /// La part de la barre que cette étape a remplie.
    pub fn share(self) -> f32 {
        match self {
            Self::Asking => 0.06,
            Self::Known => 0.24,
            Self::Agreed => 0.44,
            Self::Open => 0.74,
            Self::Decoded => 0.9,
            Self::Shown => 1.0,
        }
    }
}

pub(crate) struct Wait {
    /// L'image est à sa place depuis cet instant.
    since: Option<Instant>,
    clock: Clock,
    painted: Sprung,
    leaving: Option<Instant>,
    /// Le voile des commandes, si elles étaient là quand l'épisode a changé : la lumière ne saute pas.
    pub shaded: f32,
    /// La grande image du film est décodée depuis cet instant.
    pub sharp: Option<Instant>,
}

impl Default for Wait {
    fn default() -> Self {
        Self {
            since: None,
            clock: Clock::new(),
            painted: Sprung::at(0.0),
            leaving: None,
            shaded: 0.0,
            sharp: None,
        }
    }
}

/// Ce qu'on voit à cette image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Look {
    /// L'âge de l'attente, en secondes : le mouvement lent en part.
    pub age: f32,
    /// L'opacité de l'image fixe, et de combien elle s'est rangée dans le cadre de la vidéo.
    pub still: f32,
    pub framed: f32,
    pub words: f32,
    /// Le voile sous les mots : il reste quand ils s'en vont, celui des commandes prend sa place sans que la
    /// lumière bouge.
    pub shade: f32,
    /// La barre de l'attente ; le film arrivé, elle devient la sienne (`landing.rs`), d'où elle en était.
    pub band: f32,
    pub lands: Option<f32>,
    pub painted: f32,
    pub breath: f32,
    pub tells: bool,
    pub helps: bool,
}

impl Look {
    /// L'attente posée, sans mouvement : le temps d'un diagnostic, par-dessus un film qui jouait.
    pub const STEADY: Self = Self {
        age: 0.0,
        still: 1.0,
        framed: 0.0,
        words: 1.0,
        shade: 1.0,
        band: 1.0,
        lands: None,
        painted: 0.0,
        breath: 0.5,
        tells: false,
        helps: false,
    };

    /// Rien de la vidéo ne paraît encore.
    pub fn covers(&self) -> bool {
        self.still >= 1.0
    }
}

/// Une rampe adoucie, de 0 à 1.
pub(crate) fn smooth(level: f32) -> f32 {
    let level = level.clamp(0.0, 1.0);
    level * level * (3.0 - 2.0 * level)
}

impl Wait {
    /// L'image n'est pas encore à sa place : le voyage la porte.
    pub fn hold(&mut self) {
        self.since = None;
    }

    /// Ce qu'on voit maintenant ; `None` : la vidéo est seule à l'écran. `calm` : mouvement réduit.
    pub fn look(&mut self, now: Instant, step: Step, calm: bool) -> Option<Look> {
        let since = *self.since.get_or_insert(now);
        let waited = now.saturating_duration_since(since);
        let age = waited.as_secs_f32();
        let dt = self.clock.tick(now);
        let quiet = QUIET.as_secs_f32();
        if step == Step::Shown {
            self.leaving.get_or_insert(now);
        } else {
            self.leaving = None;
        }
        let gone = self
            .leaving
            .map_or(0.0, |at| now.saturating_duration_since(at).as_secs_f32());
        // L'attente telle qu'elle était quand la vidéo est arrivée.
        let before = age - gone;
        let span = if before < quiet { QUICK_UNVEIL } else { UNVEIL };
        if gone >= span {
            return None;
        }
        if age >= quiet && step != Step::Shown {
            self.painted.target = step.share();
            if calm {
                self.painted.land();
            } else {
                self.painted.step(BRUSH, dt);
            }
        }
        let risen = smooth((before - quiet) / WORDS_IN);
        let words = risen * (1.0 - smooth(gone / WORDS_OUT));
        let still = 1.0 - smooth(gone / span);
        let phase = (age / BREATH).fract() * std::f32::consts::TAU;
        Some(Look {
            age: if calm { 0.0 } else { age },
            still,
            framed: smooth(gone / (span * 0.7)),
            words,
            shade: risen.max(self.shaded),
            band: if step == Step::Shown { 0.0 } else { risen },
            lands: (step == Step::Shown && risen > 0.01).then_some(risen),
            painted: self.painted.value.clamp(0.0, 1.0),
            breath: if calm { 0.5 } else { 0.5 - 0.5 * phase.cos() },
            tells: step != Step::Shown && waited >= TELL,
            helps: step != Step::Shown && waited >= HELP,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn a_ready_film_shows_nothing_but_its_picture() {
        let (mut wait, start) = (Wait::default(), Instant::now());
        for ms in [0, 100, 300] {
            let look = wait.look(at(start, ms), Step::Agreed, false).unwrap();
            assert_eq!((look.words, look.band, look.still), (0.0, 0.0, 1.0), "{ms}");
        }
        let look = wait.look(at(start, 320), Step::Shown, false).unwrap();
        assert_eq!((look.words, look.still), (0.0, 1.0));
        assert!(wait.look(at(start, 600), Step::Shown, false).is_none(), "vite passée");
    }

    #[test]
    fn the_bar_fills_with_what_is_really_loaded_and_no_more() {
        let (mut wait, start) = (Wait::default(), Instant::now());
        let mut painted = 0.0;
        for ms in (0..4_000).step_by(16) {
            painted = wait.look(at(start, ms), Step::Agreed, false).unwrap().painted;
            assert!(painted <= Step::Agreed.share() + 0.001);
        }
        assert!(
            (painted - Step::Agreed.share()).abs() < 0.01,
            "arrêté à son étape : {painted}"
        );
    }

    #[test]
    fn a_long_wait_speaks_then_helps() {
        let (mut wait, start) = (Wait::default(), Instant::now());
        let mut look = |ms| wait.look(at(start, ms), Step::Agreed, false).unwrap();
        look(0);
        assert!(!look(2_900).tells);
        assert!(look(3_100).tells && !look(3_100).helps);
        assert!(look(10_100).helps);
    }

    #[test]
    fn the_bar_is_handed_over_as_it_was_and_only_if_it_was_there() {
        let (mut wait, start) = (Wait::default(), Instant::now());
        let mut before = 0.0;
        for ms in (0..2_000).step_by(16) {
            before = wait.look(at(start, ms), Step::Open, false).unwrap().painted;
        }
        let look = wait.look(at(start, 2_000), Step::Shown, false).unwrap();
        assert_eq!((look.lands, look.band), (Some(1.0), 0.0));
        assert_eq!(look.painted, before);
        let mut quick = Wait::default();
        quick.look(start, Step::Open, false);
        assert_eq!(quick.look(at(start, 200), Step::Shown, false).unwrap().lands, None);
    }

    #[test]
    fn from_one_episode_to_the_next_the_light_does_not_jump() {
        let (mut wait, start) = (Wait::default(), Instant::now());
        wait.shaded = 1.0;
        for ms in [0, 200, 500, 2_000] {
            let look = wait.look(at(start, ms), Step::Agreed, false).unwrap();
            assert_eq!(look.shade, 1.0, "{ms}");
        }
    }

    #[test]
    fn the_steps_only_go_forward() {
        let steps = [
            Step::Asking,
            Step::Known,
            Step::Agreed,
            Step::Open,
            Step::Decoded,
            Step::Shown,
        ];
        assert!(
            steps
                .windows(2)
                .all(|two| two[0] < two[1] && two[0].share() < two[1].share())
        );
        assert_eq!(Step::Shown.share(), 1.0);
    }
}
