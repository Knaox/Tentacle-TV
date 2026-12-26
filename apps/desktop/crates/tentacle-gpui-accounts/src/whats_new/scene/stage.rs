//! LA SCÈNE (`SceneStage.tsx`, `useSceneClock.ts`, `Place.tsx`, `sceneMotion.ts` de l'ancien web) :
//! un canevas LOGIQUE de 640 × 360 que la scène écrit en points exacts, rendu à l'échelle de la
//! largeur réelle (GPUI n'a pas de `transform` : chaque mesure est multipliée). L'horloge avance
//! par PAS, chacun sa durée ; au bout, la boucle repart (le canevas reparaît en fondu, jamais de
//! rembobinage). Une valeur animée est une FONCTION DU PAS : le changement de pas l'anime, de là
//! où elle était à là où elle va. Seules l'opacité et la place bougent.
//!
//! Mouvement réduit : l'image finale, fixe — aucune horloge ne tourne.
//!
//! Une scène dessine dans la peau de SES films (`Stage::skin`, `palette_of`), en clair comme en sombre.
use std::time::{Duration, Instant};

use gpui::{Div, Pixels, Styled, div, px};
use tentacle_gpui_kit::theme::{self, Palette, Skin, SkinPalettes};

pub const STAGE_W: f32 = 640.0;
pub const STAGE_H: f32 = 360.0;
/// Les coins d'une scène, en points de l'écran.
pub const CORNER: f32 = 14.0;

/// Les courbes des scènes (`sceneTween`, `sceneSpring`, `cursorTravel`).
#[derive(Clone, Copy)]
pub enum Motion {
    /// Apparitions et fondus : 450 ms, `ease-out`.
    Tween,
    /// Déplacements et levées : un ressort doux, 520 ms.
    Spring,
    /// Le pointeur voyage à durée fixe : 550 ms, sans rebond.
    Cursor,
    /// Un changement d'état (une coche, un interrupteur) : 220 ms.
    Fast,
    /// Un vol d'un bout à l'autre de la scène : 760 ms, sans rebond.
    Travel,
    /// Un long glissement (une page qui défile, un curseur qu'on tire) : 1 400 ms.
    Glide,
    /// Une vidéo qui joue, une caméra qui avance : tout le pas, sans à-coup (`Spec::plays`).
    Film,
}

impl Motion {
    fn duration_ms(self) -> f32 {
        match self {
            Self::Tween => 450.0,
            Self::Spring => 520.0,
            Self::Cursor => 550.0,
            Self::Fast => 220.0,
            Self::Travel => 760.0,
            Self::Glide => 1400.0,
            Self::Film => FILM_MS,
        }
    }

    fn ease(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Tween | Self::Fast => theme::ease_out_css()(t),
            Self::Spring => theme::ease_spring()(t),
            Self::Cursor => theme::cubic_bezier(0.45, 0.05, 0.25, 1.0)(t),
            Self::Travel => theme::cubic_bezier(0.7, 0.0, 0.2, 1.0)(t),
            Self::Glide => theme::ease_in_out_css()(t),
            Self::Film => t,
        }
    }
}

/// La plus longue des transitions : tant qu'on y est, une image par trame ; ensuite, un réveil au
/// pas suivant, et rien entre deux (rien ne tourne au repos).
pub const TRANSITION_MS: f32 = 1420.0;
/// La durée d'un plan : un pas où une vidéo joue s'y cale.
pub const FILM_MS: f32 = 2600.0;
/// Le fondu du canevas quand la boucle repart.
const CYCLE_FADE_MS: f32 = 450.0;

/// L'horloge d'une scène : depuis quand elle joue.
pub struct SceneClock {
    started: Instant,
}

/// Où en est l'horloge.
#[derive(Clone, Copy, Debug)]
pub struct Tick {
    pub step: usize,
    /// Depuis le début du pas, en millisecondes.
    pub since: f32,
    pub cycle: u32,
    /// Jusqu'au pas suivant (`None` : mouvement réduit, rien ne tourne).
    pub next_in: Option<Duration>,
}

impl SceneClock {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }

    pub fn tick(&self, steps: &[u32], reduced: bool) -> Tick {
        let last = steps.len().saturating_sub(1);
        let total: u64 = steps.iter().map(|&ms| u64::from(ms)).sum();
        if reduced || total == 0 {
            return Tick {
                step: last,
                since: f32::MAX,
                cycle: 0,
                next_in: None,
            };
        }
        let elapsed = self.started.elapsed().as_millis() as u64;
        let (cycle, mut rest) = (elapsed / total, elapsed % total);
        let mut step = 0;
        while step < last && rest >= u64::from(steps[step]) {
            rest -= u64::from(steps[step]);
            step += 1;
        }
        let remaining = u64::from(steps[step]).saturating_sub(rest).max(1);
        Tick {
            step,
            since: rest as f32,
            cycle: cycle as u32,
            next_in: Some(Duration::from_millis(remaining)),
        }
    }
}

/// Ce que reçoit une scène pour se dessiner.
pub struct Stage {
    pub scale: f32,
    pub tick: Tick,
    pub steps: &'static [u32],
    pub reduced: bool,
    pub palette: Palette,
}

/// La palette d'un film, telle que la page la porte : claire ou sombre, comme l'app.
pub fn palette_of(skin: Skin) -> Palette {
    if theme::reads_light() {
        skin.stage().light()
    } else {
        skin.stage().dark()
    }
}

impl Stage {
    /// Une longueur du canevas, à l'échelle.
    pub fn s(&self, value: f32) -> Pixels {
        px(value * self.scale)
    }

    /// Les coins du cadre, en points du canevas : GPUI ne rogne qu'à angle droit, ce qui touche un bord les porte.
    pub fn corner(&self) -> f32 {
        CORNER / self.scale
    }

    pub fn step(&self) -> usize {
        self.tick.step
    }

    /// La valeur à cet instant d'une grandeur décrite PAR PAS : chaque changement de pas l'anime
    /// depuis là où elle était (un pas plus court que sa transition la laisse en route, comme un
    /// ressort qu'on relance), à la courbe donnée. Mouvement réduit : la valeur du dernier pas.
    pub fn value(&self, motion: Motion, at: impl Fn(usize) -> f32) -> f32 {
        let step = self.tick.step;
        if self.reduced {
            return at(step);
        }
        let duration = motion.duration_ms();
        let mut value = at(0);
        for k in 1..=step {
            let spent = if k == step {
                self.tick.since
            } else {
                self.steps.get(k).copied().unwrap_or(0) as f32
            };
            let target = at(k);
            value += (target - value) * motion.ease(spent / duration);
        }
        value
    }

    /// Visible au pas `k` ? — en opacité animée (`Tween`).
    pub fn fade(&self, visible: impl Fn(usize) -> bool) -> f32 {
        self.value(Motion::Tween, |k| if visible(k) { 1.0 } else { 0.0 })
    }

    /// L'arrivée d'une chose qui part au pas `from`, `delay` ms après lui : 0 avant, 1 une fois là.
    pub fn arrive(&self, from: usize, delay: f32, motion: Motion) -> f32 {
        match self.tick.step {
            step if step < from => 0.0,
            step if step > from || self.reduced => 1.0,
            _ => motion.ease((self.tick.since - delay) / motion.duration_ms()),
        }
    }

    /// La peau à cet instant, d'un film à l'autre : `at(pas)` dit celle de chaque pas.
    pub fn skin(&self, at: impl Fn(usize) -> Skin) -> Skin {
        let step = self.tick.step;
        let before = at(step.saturating_sub(1));
        before.mix(at(step), self.arrive(step, 0.0, Motion::Tween))
    }

    /// L'opacité du canevas entier : il reparaît en fondu quand la boucle repart.
    pub fn canvas_opacity(&self) -> f32 {
        if self.reduced || self.tick.cycle == 0 || self.tick.step > 0 {
            return 1.0;
        }
        Motion::Tween.ease(self.tick.since / CYCLE_FADE_MS)
    }

    /// Une boîte posée en points du canevas (gauche, haut, largeur, hauteur).
    pub fn place(&self, x: f32, y: f32, w: f32, h: f32) -> Div {
        div()
            .absolute()
            .left(self.s(x))
            .top(self.s(y))
            .w(self.s(w))
            .h(self.s(h))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: &[u32] = &[1000, 500, 2000];

    fn stage_at(step: usize, since: f32, reduced: bool) -> Stage {
        Stage {
            scale: 1.0,
            tick: Tick {
                step,
                since,
                cycle: 0,
                next_in: None,
            },
            steps: STEPS,
            reduced,
            palette: theme::palette(),
        }
    }

    #[test]
    fn reduced_motion_pins_the_last_step_and_never_ticks() {
        let tick = SceneClock::new().tick(STEPS, true);
        assert_eq!(tick.step, 2);
        assert!(tick.next_in.is_none(), "rien ne tourne sous mouvement réduit");
    }

    #[test]
    fn a_fresh_clock_starts_on_the_first_step() {
        let tick = SceneClock::new().tick(STEPS, false);
        assert_eq!((tick.step, tick.cycle), (0, 0));
        assert!(tick.next_in.is_some_and(|next| next.as_millis() <= 1000));
    }

    #[test]
    fn a_value_animates_from_where_it_was_to_its_step() {
        let at = |k: usize| if k >= 1 { 100.0 } else { 0.0 };
        assert_eq!(stage_at(0, 500.0, false).value(Motion::Tween, at), 0.0);
        let half = stage_at(1, 100.0, false).value(Motion::Tween, at);
        assert!(half > 0.0 && half < 100.0, "en route : {half}");
        assert_eq!(stage_at(1, 450.0, false).value(Motion::Tween, at), 100.0);
        assert_eq!(stage_at(2, 0.0, false).value(Motion::Tween, at), 100.0, "déjà arrivée");
        assert_eq!(stage_at(2, 0.0, true).value(Motion::Tween, at), 100.0);
    }

    #[test]
    fn a_batch_enters_in_cascade() {
        let stage = stage_at(1, 100.0, false);
        let here = |from, delay| stage.arrive(from, delay, Motion::Tween);
        assert!(here(1, 0.0) > here(1, 50.0), "le premier d'abord");
        assert_eq!((here(1, 100.0), here(2, 0.0)), (0.0, 0.0), "pas encore");
        assert_eq!(here(0, 300.0), 1.0, "entré");
    }
}
