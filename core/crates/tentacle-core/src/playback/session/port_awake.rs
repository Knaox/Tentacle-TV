//! L'ÉCRAN DU TÉLÉPHONE pendant un film lu par mpv : la règle est celle du bureau (`playback::keep_awake`) — allumé tant
//! qu'il joue, cinq minutes encore à la pause, puis le délai du système. Le natif obéit (`PlayerNativeOrder::Awake`).
//! Le lecteur du système s'en charge lui-même ; diffusé sur une télé, le téléphone peut s'éteindre.

use super::native::PlayerNativeOrder;
use super::order::PlayerEngine;
use super::report::PlayerPhase;
use super::seat::Seat;
use super::state::Session;
use crate::host::TaskHandle;
use crate::playback::keep_awake::{Activity, Hold, Source, decide, recheck_in_ms};

#[derive(Default)]
pub(super) struct Awake {
    on: bool,
    /// Depuis quand le film ne joue plus.
    still_since: Option<u64>,
    timer: Option<TaskHandle>,
}

impl Awake {
    pub fn stop(&mut self) {
        if let Some(timer) = self.timer.take() {
            timer.cancel();
        }
        self.on = false;
    }

    /// Un autre lecteur se présente : il ne sait rien de ce qui a été dit.
    pub fn forget(&mut self) {
        self.on = false;
    }
}

impl Session {
    /// Ce que fait le film, pour la règle ; `None` : un autre lecteur que mpv.
    fn activity(&mut self, clock: u64) -> Option<Activity> {
        // Personne n'est là pour l'entendre : on le lui dira quand il se présentera.
        if self.port.here != Some(PlayerEngine::Mpv) || self.native_player() != Some(PlayerEngine::Mpv) {
            return None;
        }
        let still = match self.port.facts.phase {
            PlayerPhase::Idle | PlayerPhase::Failed => return Some(Activity::Stopped),
            PlayerPhase::Ended => true,
            PlayerPhase::Loading | PlayerPhase::Ready => self.port.paused,
        };
        if !still {
            self.port.awake.still_since = None;
            return Some(Activity::Playing);
        }
        let since = *self.port.awake.still_since.get_or_insert(clock);
        Some(Activity::Paused {
            for_ms: clock.saturating_sub(since),
        })
    }
}

impl Seat {
    /// Après chaque changement du lecteur : l'écran reste-t-il allumé ?
    pub(super) fn follow_awake(&self) {
        let clock = self.clock();
        let step = self.with(|session| {
            let activity = session.activity(clock)?;
            let sources = [Source {
                picture: true,
                activity,
            }];
            let on = decide(&sources) == Hold::Display;
            let awake = &mut session.port.awake;
            if let Some(timer) = awake.timer.take() {
                timer.cancel();
            }
            let changed = std::mem::replace(&mut awake.on, on) != on;
            Some((changed.then_some(on), recheck_in_ms(&sources)))
        });
        let Some((order, again)) = step.flatten() else { return };
        if let Some(on) = order {
            self.tell_the_player(PlayerNativeOrder::Awake { on });
        }
        if let Some(wait) = again {
            let seat = self.clone();
            let timer = self.context.timers.after(wait, move || seat.follow_awake());
            self.with(|session| session.port.awake.timer = Some(timer));
        }
    }
}
