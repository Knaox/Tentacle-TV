//! OÙ L'ON VISAIT : sans réseau, mpv renonce à un saut au bout d'une vingtaine de secondes, va de lui-même à la dernière image
//! du fichier et se dit « fini ». Pris au mot, il montrait la page de fin d'un film à peine commencé, lançait l'épisode
//! suivant, et Jellyfin le comptait vu. Un lecteur qui se retrouve à la fin alors qu'on l'envoyait ailleurs a PERDU son flux,
//! à l'endroit visé.
//!
//! Où on l'envoyait : le moteur le sait de ses propres ordres ; un lecteur qui se déplace aussi de lui-même (la barre du bureau,
//! ses flèches, sa petite fenêtre) le raconte (`PlayerFacts::aimed_seconds`). La règle, elle, n'est qu'ici.

use super::report::{PlayerFacts, PlayerFault, PlayerPhase, cut_short};
use super::state::Session;

/// Le film a avancé jusque-là passé l'endroit visé : il y joue vraiment. mpv annonce sa cible bien avant d'y être.
const MOVED_S: f64 = 0.2;
/// Au-delà, ce n'est plus de là qu'il joue.
const AROUND_S: f64 = 60.0;
/// La dernière image d'un fichier n'est pas toujours sa dernière seconde.
const AT_THE_END_S: f64 = 5.0;

#[derive(Default)]
pub(super) struct Aim {
    /// L'endroit visé (temps du lecteur), tant que le film n'y a pas avancé.
    at: Option<f64>,
    /// Le dernier saut que le lecteur a raconté.
    told: Option<f64>,
    /// Il a renoncé.
    lost: bool,
}

impl Session {
    /// Le lecteur reçoit l'ordre d'aller là (temps du lecteur).
    pub(super) fn send_to(&mut self, seconds: f64) {
        let aim = &mut self.waits.aim;
        (aim.at, aim.lost) = (Some(seconds), false);
    }

    /// Un flux perdu pendant un saut : l'endroit du film où l'on allait, à montrer et à rouvrir.
    pub(super) fn lost_on_the_way(&self) -> Option<f64> {
        let aim = &self.waits.aim;
        aim.at.filter(|_| aim.lost).map(|seconds| seconds + self.offset())
    }

    /// Les faits d'un lecteur qui a renoncé, remis en vérité ; tous les autres, tels quels.
    pub(super) fn or_lost_on_the_way(&mut self, mut facts: PlayerFacts) -> PlayerFacts {
        let told = facts.aimed_seconds;
        if told.is_some() && told != self.waits.aim.told {
            self.waits.aim = Aim {
                at: told,
                told,
                lost: false,
            };
        } else if told.is_some() && facts.seeking {
            // Le même endroit, visé une fois de plus.
            self.waits.aim.at = told;
        }
        // Un fichier de l'appareil n'a pas de réseau à perdre ; un échec déjà dit garde ses mots.
        let sure = self.kept.is_some() || facts.phase == PlayerPhase::Failed;
        let Some(aimed) = self.waits.aim.at.filter(|_| !sure) else {
            return facts;
        };
        let there = |at: f64| at > aimed + MOVED_S && at <= aimed + AROUND_S;
        if facts.is_playing() && !facts.seeking && facts.position_seconds.is_some_and(there) {
            (self.waits.aim.at, self.waits.aim.lost) = (None, false);
            return facts;
        }
        let film = self.watch().and_then(|watch| watch.runtime_seconds);
        let end = facts.duration_seconds.or(film.map(|seconds| seconds - self.offset()));
        let at_the_end = facts.phase == PlayerPhase::Ended
            || facts
                .position_seconds
                .zip(end)
                .is_some_and(|(at, end)| at >= end - AT_THE_END_S);
        if at_the_end && cut_short(Some(aimed), end) {
            facts.phase = PlayerPhase::Failed;
            facts.fault = Some(PlayerFault::StreamLost);
            facts.position_seconds = Some(aimed);
            self.waits.aim.lost = true;
        }
        facts
    }
}
