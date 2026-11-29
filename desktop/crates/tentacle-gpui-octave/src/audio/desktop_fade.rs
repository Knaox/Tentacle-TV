//! La TRANSITION DOUCE du moteur du bureau — le pendant de `html/htmlCrossfade.ts`
//! pour libmpv : le titre qui arrive joue sur la SECONDE platine (son cœur mpv,
//! ses en-têtes), les deux sonnent ensemble, le volume de chacun mené le long des
//! courbes à puissance constante (cos² + sin² = 1 : ni creux ni bosse).
//!
//! Une seule HORLOGE mène le fondu : la position du titre qui ARRIVE. Une pause,
//! un temps de chargement gèlent donc les deux courbes ensemble. Les volumes sont
//! reposés à chaque battement de position de l'une ou l'autre platine. À
//! mi-fondu, le titre qui arrive devient le COURANT (`advanced`).

use std::f64::consts::FRAC_PI_2;

use crate::audio::port::AudioNews;

use super::desktop_audio::DesktopAudio;

/// Un fondu en cours.
pub struct Fade {
    duration_ms: f64,
    /// La moitié est passée : le titre qui arrive est devenu le courant.
    pub(super) passed_mid: bool,
}

/// Le gain du titre qui PART et de celui qui ARRIVE à la fraction `x` du fondu.
pub(super) fn gains(x: f64) -> (f64, f64) {
    let angle = x.clamp(0.0, 1.0) * FRAC_PI_2;
    (angle.cos(), angle.sin())
}

impl DesktopAudio {
    /// Un battement de position : le fondu commence quand le courant approche de sa fin, puis avance.
    pub(super) fn fade_step(&self) {
        if self.fade.borrow().is_none() {
            self.maybe_start_fade();
        }
        self.fade_tick();
    }

    fn maybe_start_fade(&self) {
        let Some(fade_ms) = self.fade_next.borrow().as_ref().map(|(_, _, ms)| *ms) else {
            return;
        };
        {
            let deck = self.decks[self.cur()].borrow();
            let Some(duration) = deck.duration_ms else { return };
            if deck.paused || deck.idle || deck.position_ms < duration - fade_ms {
                return;
            }
        }
        let Some((key, source, _)) = self.fade_next.borrow_mut().take() else {
            return;
        };
        let other = self.oth();
        if !self.ensure(other) {
            // Pas de seconde platine : le suivant s'ouvrira à la fin du titre, sans fondu.
            self.decks[self.cur()].borrow_mut().held = Some((key, source));
            return;
        }
        let mut deck = self.decks[other].borrow_mut();
        deck.set_volume(0.0);
        deck.open(key, &source, 0.0);
        deck.set("pause", "no");
        deck.paused = false;
        drop(deck);
        *self.fade.borrow_mut() = Some(Fade {
            duration_ms: fade_ms,
            passed_mid: false,
        });
        let at = self.decks[self.cur()].borrow().position_ms;
        super::bench_trace(|| format!("départ {fade_ms} à {}", at.round()));
    }

    /// Les deux volumes au point où en est le titre qui arrive ; la bascule à mi-chemin, la fin.
    fn fade_tick(&self) {
        let Some((duration_ms, passed_mid)) = self
            .fade
            .borrow()
            .as_ref()
            .map(|fade| (fade.duration_ms, fade.passed_mid))
        else {
            return;
        };
        // Avant la moitié, le titre qui arrive est sur « l'autre » platine ; après, il est le courant.
        let (from, to) = if passed_mid {
            (self.oth(), self.cur())
        } else {
            (self.cur(), self.oth())
        };
        let x = (self.decks[to].borrow().position_ms / duration_ms).clamp(0.0, 1.0);
        let (out, into) = gains(x);
        let volume = self.volume.get();
        self.decks[from].borrow().set_volume(volume * out);
        self.decks[to].borrow().set_volume(volume * into);
        if !passed_mid && x >= 0.5 {
            super::bench_trace(|| format!("moitié sortant={out:.3} entrant={into:.3}"));
            self.fade_mid();
        }
        if x >= 1.0 {
            self.finish_fade();
        }
    }

    /// Mi-fondu : le titre qui arrive devient le courant.
    fn fade_mid(&self) {
        if let Some(fade) = self.fade.borrow_mut().as_mut() {
            fade.passed_mid = true;
        }
        let from_key = self.decks[self.cur()].borrow().keys.first().cloned();
        self.current.set(self.oth());
        let to_key = self.decks[self.cur()].borrow().keys.first().cloned();
        (self.sink)(AudioNews::Advanced { from_key, to_key });
        self.report("playing");
    }

    /// Fin du fondu : le titre parti est libéré, celui qui reste sonne à plein.
    fn finish_fade(&self) {
        let Some(fade) = self.fade.borrow_mut().take() else {
            return;
        };
        if fade.passed_mid {
            self.decks[self.oth()].borrow_mut().clear();
        }
        super::bench_trace(|| "fin".to_owned());
        self.decks[self.cur()].borrow().set_volume(self.volume.get());
    }

    /// Le titre qui part s'est tu avant la fin des courbes (sa fin réelle) : rien ne reste à mener.
    pub(super) fn fade_source_ended(&self, index: usize) {
        let passed_mid = self.fade.borrow().as_ref().is_some_and(|fade| fade.passed_mid);
        let leaving = if passed_mid { self.oth() } else { self.cur() };
        if index != leaving {
            return;
        }
        if !passed_mid {
            self.fade_mid();
        }
        self.finish_fade();
    }

    /// Un geste coupe net (un autre titre, un saut, l'arrêt) : le fondu s'arrête là.
    pub(super) fn cancel_fade(&self) {
        let Some(fade) = self.fade.borrow_mut().take() else {
            return;
        };
        // Avant la moitié, le suivant lancé en avance se tait ; après, le titre parti est libéré.
        let _ = fade.passed_mid;
        self.decks[self.oth()].borrow_mut().clear();
        self.decks[self.cur()].borrow().set_volume(self.volume.get());
    }

    /// La pause et la reprise valent pour les DEUX platines pendant un fondu.
    pub(super) fn pause_all(&self, paused: bool) {
        let value = if paused { "yes" } else { "no" };
        let both = self.fade.borrow().is_some();
        for (index, deck) in self.decks.iter().enumerate() {
            if both || index == self.cur() {
                deck.borrow().set("pause", value);
            }
        }
    }
}

#[cfg(test)]
#[path = "desktop_fade_tests.rs"]
mod tests;
