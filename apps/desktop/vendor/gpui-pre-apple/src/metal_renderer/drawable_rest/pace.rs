//! TENTACLE (retouche n° 3) — QUAND rendre la réserve d'images d'une couche. PUR, testé
//! (`rustc --test` sur ce fichier : la crate retouchée ne compile pas ses essais seule).
use std::time::{Duration, Instant};

/// Le pas de la règle. Sans image depuis ce temps, la réserve d'une couche est rendue ; une couche qui
/// se redessine encore est jugée sur des tranches de cette durée. Trois secondes : une pause dans un
/// défilement ne rend rien (la reprise n'alloue rien), un écran qu'on regarde rend tout.
pub const REST: Duration = Duration::from_secs(3);
/// Sous cette cadence moyenne sur une tranche, une couche se redessine DE LOIN EN LOIN (une barre de
/// lecture quatre fois par seconde, un curseur qui clignote) : deux images lui suffisent, et une image
/// à réallouer toutes les trois secondes (0,5 ms) ne se voit pas. Au-dessus, c'est une animation ou un
/// défilement (GPUI les rend à la cadence de l'écran, 60 à 120 images par seconde) : on ne touche à rien.
pub const FLUID: f64 = 20.0;
/// Trois images de suite à moins de cela l'une de l'autre, la dernière à l'instant : une animation est
/// EN COURS — on ne lui retire rien sous les pieds, même si sa tranche a été calme jusque-là. (Trois, pas
/// deux : deux réveils rapprochés d'une page au repos ne font pas une animation.)
pub const RUNNING: Duration = Duration::from_millis(50);

/// Ce que décide un passage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// Rendre la réserve maintenant (l'image à l'écran reste).
    pub release: bool,
    /// Repasser à cet instant (`None` : plus rien à surveiller tant que rien n'est présenté).
    pub again: Option<Instant>,
}

/// Ce qu'une couche a présenté depuis que sa réserve a été rendue (ou depuis la tranche en cours).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pace {
    /// La dernière image présentée (`None` : aucune depuis le dernier rendu de la réserve).
    last: Option<Instant>,
    /// Les deux derniers écarts entre images (le plus récent d'abord).
    gaps: [Option<Duration>; 2],
    /// Le début de la tranche en cours, et ses images.
    since: Option<Instant>,
    frames: u32,
}

impl Pace {
    /// Une image vient d'être présentée.
    pub fn presented(&mut self, now: Instant) {
        self.since.get_or_insert(now);
        self.frames = self.frames.saturating_add(1);
        self.gaps = [self.last.map(|last| now.saturating_duration_since(last)), self.gaps[0]];
        self.last = Some(now);
    }

    /// Un passage, à `now`.
    ///
    /// - Au REPOS (`REST` sans image) : la réserve est rendue, il ne reste que l'image à l'écran.
    /// - Redessinée DE LOIN EN LOIN (moins de `FLUID` images par seconde sur la tranche) : rendue aussi,
    ///   en fin de tranche — elle retombe à deux images, même si une rafale l'avait portée à trois.
    /// - En ANIMATION (cadence de l'écran) : rien, une nouvelle tranche commence.
    pub fn pass(&mut self, now: Instant) -> Verdict {
        let (Some(last), Some(since)) = (self.last, self.since) else {
            return Verdict { release: false, again: None };
        };
        if now.saturating_duration_since(last) >= REST {
            *self = Self::default();
            return Verdict { release: true, again: None };
        }
        let span = now.saturating_duration_since(since);
        if span < REST {
            return Verdict { release: false, again: Some(since + REST) };
        }
        let running = now.saturating_duration_since(last) < RUNNING * 2
            && self.gaps.iter().all(|gap| gap.is_some_and(|gap| gap < RUNNING));
        let sparse = !running && f64::from(self.frames) / span.as_secs_f64() < FLUID;
        // Une nouvelle tranche : le repos se juge toujours sur la dernière image.
        self.since = Some(now);
        self.frames = 0;
        Verdict { release: sparse, again: Some((last + REST).min(now + REST)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(8);
    const TICK: Duration = Duration::from_millis(250);

    /// Joue la règle comme le fait le mécanisme : un passage `REST` après la première image, puis à
    /// chaque instant demandé ; rend les instants des rendus (en ms depuis le départ).
    fn run(start: Instant, frames: &[Duration], until: Duration) -> Vec<u128> {
        let (mut pace, mut released, mut next) = (Pace::default(), Vec::new(), None::<Instant>);
        let mut frames = frames.iter().map(|at| start + *at).peekable();
        let end = start + until;
        loop {
            // Le prochain évènement : une image, ou un passage.
            let frame = frames.peek().copied();
            let at = match (frame, next) {
                (Some(frame), Some(pass)) if frame <= pass => frame,
                (Some(frame), None) => frame,
                (_, Some(pass)) => pass,
                (None, None) => break,
            };
            if at > end {
                break;
            }
            if frame == Some(at) {
                frames.next();
                pace.presented(at);
                next.get_or_insert(at + REST);
                continue;
            }
            let verdict = pace.pass(at);
            if verdict.release {
                released.push((at - start).as_millis());
            }
            // Comme le mécanisme : jamais deux passages à moins d'un quart de seconde.
            next = verdict.again.map(|again| again.max(at + Duration::from_millis(250)));
        }
        released
    }

    fn every(step: Duration, from: Duration, to: Duration) -> Vec<Duration> {
        let mut out = Vec::new();
        let mut at = from;
        while at < to {
            out.push(at);
            at += step;
        }
        out
    }

    #[test]
    fn a_layer_that_presented_nothing_owes_nothing() {
        assert_eq!(Pace::default().pass(Instant::now()), Verdict { release: false, again: None });
    }

    #[test]
    fn at_rest_the_reserve_goes_three_seconds_after_the_last_frame() {
        let start = Instant::now();
        // Une seconde de défilement à 120 images par seconde, puis plus rien.
        let frames = every(FRAME, Duration::ZERO, Duration::from_secs(1));
        let last = frames.last().copied().unwrap();
        let released = run(start, &frames, Duration::from_secs(30));
        assert_eq!(released.len(), 1, "rendue une fois, puis plus aucun passage");
        let at = Duration::from_millis(released[0] as u64);
        assert!(at >= last + REST && at <= last + REST + Duration::from_millis(300), "{released:?}");
    }

    #[test]
    fn an_animation_keeps_its_reserve() {
        let start = Instant::now();
        // Vingt secondes d'animation à la cadence de l'écran : jamais rendue pendant.
        let frames = every(FRAME, Duration::ZERO, Duration::from_secs(20));
        assert!(run(start, &frames, Duration::from_secs(20)).is_empty());
    }

    #[test]
    fn sparse_frames_do_not_keep_a_burst_reserve() {
        let start = Instant::now();
        // La barre de lecture d'Octave : quatre images par seconde, sans fin — avec, toutes les douze
        // secondes, la rafale d'un changement de titre (300 ms à la cadence de l'écran) et, entre deux,
        // des PAIRES d'images rapprochées (deux réveils à 40 ms l'un de l'autre).
        let mut frames = every(TICK, Duration::ZERO, Duration::from_secs(60));
        for burst in 0..5u64 {
            let from = Duration::from_secs(burst * 12 + 1);
            frames.extend(every(FRAME, from, from + Duration::from_millis(300)));
        }
        frames.extend(every(TICK, Duration::from_millis(40), Duration::from_secs(60)));
        frames.sort();
        let released = run(start, &frames, Duration::from_secs(60));
        // Rendue à chaque tranche (toutes les trois secondes à peu près) : jamais plus de quelques
        // secondes à trois images.
        assert!(released.len() >= 12, "{released:?}");
        assert!(released.windows(2).all(|pair| pair[1] - pair[0] <= 7_000), "{released:?}");
    }

    #[test]
    fn a_running_animation_is_never_stripped_even_after_a_quiet_slice() {
        let start = Instant::now();
        // Un geste bref, 2,6 s de pause, puis un défilement qui commence juste avant la fin de la
        // tranche : la tranche est calme en moyenne, mais l'animation court — rien n'est rendu.
        let mut frames = every(FRAME, Duration::ZERO, Duration::from_millis(100));
        frames.extend(every(FRAME, Duration::from_millis(2_700), Duration::from_millis(5_000)));
        let released = run(start, &frames, Duration::from_millis(5_000));
        assert!(released.is_empty(), "{released:?}");
    }

    #[test]
    fn a_pause_shorter_than_the_rest_keeps_the_reserve() {
        let start = Instant::now();
        // Défiler une seconde, s'arrêter deux secondes, défiler encore une seconde.
        let mut frames = every(FRAME, Duration::ZERO, Duration::from_secs(1));
        frames.extend(every(FRAME, Duration::from_secs(3), Duration::from_secs(4)));
        let released = run(start, &frames, Duration::from_millis(4_100));
        assert!(released.is_empty(), "{released:?}");
    }
}
