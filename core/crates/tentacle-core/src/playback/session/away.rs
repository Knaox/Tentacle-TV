//! L'APP PARTIE DERRIÈRE, sur Android : la lecture s'y arrête, et l'encodage que Jellyfin poursuit ne sert plus personne.
//! Une courte absence (une notification, un appel refusé) ne coûte rien ; au bout d'une minute la conversion est rendue,
//! et le retour la rouvre au même endroit. Le JavaScript dort alors : c'est ici, au moteur, que la minute se compte.
//!
//! L'app ne le dit que si plus rien ne se regarde : ni image dans l'image, ni diffusion, ni le son d'iOS, qui continue.

use super::reports::Dispatch;
use super::seat::Seat;
use crate::host::TaskHandle;

/// L'absence qu'on laisse passer avant de rendre l'encodage.
const GRACE_MS: u64 = 60_000;

#[derive(Default)]
pub(super) struct Away {
    on: bool,
    /// L'encodage a été rendu : le retour rouvre.
    released: bool,
    timer: Option<TaskHandle>,
}

impl Away {
    pub fn is_on(&self) -> bool {
        self.on
    }

    pub fn stop(&mut self) {
        if let Some(timer) = self.timer.take() {
            timer.cancel();
        }
    }
}

impl Seat {
    /// L'app part derrière (`active`), ou revient.
    pub(super) fn away(&self, active: bool) {
        let returns = self.with(|session| {
            if std::mem::replace(&mut session.away.on, active) == active {
                return None;
            }
            session.away.stop();
            let released = std::mem::take(&mut session.away.released);
            (!active && released).then(|| {
                session.join_paused = session.facts.paused;
                session.resting_place()
            })
        });
        if let Some(at) = returns.flatten() {
            log::info!("[lecteur] retour devant : la conversion se rouvre");
            return self.reopen(at);
        }
        if !active {
            return;
        }
        let seat = self.clone();
        let timer = self.context.timers.after(GRACE_MS, move || seat.release_while_away());
        self.with(|session| session.away.timer = Some(timer));
    }

    fn release_while_away(&self) {
        let release = self.with(|session| {
            session.away.timer = None;
            // Un fichier lu tel quel n'occupe pas le serveur : rien à rendre, et rien à recharger au retour.
            let converts = session.stream.as_ref().is_some_and(|stream| !stream.is_direct_play);
            session.away.released = converts;
            converts
        });
        if release == Some(true) {
            log::info!("[lecteur] app derrière depuis une minute : la conversion est rendue");
            self.post(Dispatch::Stop);
        }
    }
}
