//! OÙ L'ON VISAIT : sans réseau, mpv renonce à un saut au bout d'une vingtaine de secondes, va de lui-même à la dernière image
//! du fichier et se dit « fini ». Pris au mot, il montrait la page de fin d'un film à peine commencé, et Jellyfin le comptait
//! vu. Un lecteur qui se retrouve à la fin alors qu'on l'envoyait ailleurs a PERDU son flux, à l'endroit visé.
//!
//! Au téléphone seulement. Le bureau a le MÊME défaut (mpv y fait pareil, vérifié à ses réglages le 27/12) : il se corrigera à
//! part, en levant la garde d'`aim_at`.

use super::report::{PlayerFacts, PlayerFault, PlayerNotice, PlayerPhase, cut_short};
use super::state::Session;

/// Un saut a atterri s'il tombe à moins de cela de l'endroit visé (une image clé, un segment).
const LANDED_WITHIN_S: f64 = 60.0;
/// La dernière image d'un fichier n'est pas toujours sa dernière seconde.
const AT_THE_END_S: f64 = 5.0;

impl Session {
    /// Le lecteur reçoit l'ordre d'aller là (temps du lecteur).
    pub(super) fn aim_at(&mut self, seconds: f64) {
        self.waits.aimed = self.on_a_phone().then_some(seconds);
    }

    /// Les faits d'un lecteur qui a renoncé, remis en vérité ; ceux d'un saut réussi, tels quels.
    pub(super) fn or_lost_on_the_way(&mut self, mut facts: PlayerFacts, notices: &[PlayerNotice]) -> PlayerFacts {
        let Some(aimed) = self.waits.aimed else { return facts };
        let near = |seconds: f64| (seconds - aimed).abs() <= LANDED_WITHIN_S;
        let landed = notices
            .iter()
            .any(|notice| matches!(notice, PlayerNotice::SeekLanded { seconds } if near(*seconds)));
        // Un lecteur qui ne dit pas ses atterrissages : l'image qui avance passé l'endroit visé le prouve.
        let past = facts
            .position_seconds
            .is_some_and(|at| at >= aimed && near(at) && facts.is_playing() && !facts.seeking);
        if landed || past {
            self.waits.aimed = None;
            return facts;
        }
        let at_the_end = match (facts.position_seconds, facts.duration_seconds) {
            (Some(at), Some(end)) => at >= end - AT_THE_END_S,
            _ => false,
        };
        if at_the_end && cut_short(Some(aimed), facts.duration_seconds) {
            facts.phase = PlayerPhase::Failed;
            facts.fault = Some(PlayerFault::StreamLost);
            facts.position_seconds = Some(aimed);
        }
        facts
    }
}
