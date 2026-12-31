//! QUI COUPE LE FILM, QUI LE REND : la règle est celle de la musique (`crate::sound`) — un appel le met en pause puis le rend,
//! une autre app qui joue attend « Lecture ». Le lecteur s'est DÉJÀ tu quand il dit le fait ; la reprise est un ordre, qu'une
//! salle « Regarder ensemble » donne à tous. mpv dit ses faits en natif, le lecteur du système par l'app.

use super::order::PlayerOrder;
use super::seat::Seat;
use crate::sound::{SoundFact, SoundVerdict};

/// Le lecteur du système se met en pause de lui-même, et le dit parfois avant le fait qui l'a coupé (millisecondes).
const JUST_PAUSED_MS: u64 = 700;

impl Seat {
    /// Un fait du système.
    pub(super) fn sound_heard(&self, fact: SoundFact) {
        let clock = self.clock();
        let heard = self.with(|session| {
            let native = session.native_player().is_some();
            let playing = if native {
                !session.port.paused
            } else {
                let just = session
                    .quiet_since
                    .is_some_and(|at| clock.saturating_sub(at) < JUST_PAUSED_MS);
                !session.facts.paused || just
            };
            let mut watch = session.sound;
            let verdict = watch.hear(playing, fact);
            session.sound = watch;
            (verdict, native, watch)
        });
        let Some((verdict, native, watch)) = heard else { return };
        match verdict {
            SoundVerdict::Nothing => {}
            SoundVerdict::Pause if native => self.paused_by_itself(true),
            SoundVerdict::Pause => {
                self.order(PlayerOrder::Pause);
                // Cette pause-là n'est celle de personne : la reprise reste due.
                self.with(|session| session.sound = watch);
            }
            SoundVerdict::Resume => self.play_asked(),
        }
    }

    /// Quelqu'un a touché à la lecture : la fin d'un appel ne relancera rien.
    pub(super) fn forget_the_cut(&self) {
        self.with(|session| session.sound.forget());
    }
}
