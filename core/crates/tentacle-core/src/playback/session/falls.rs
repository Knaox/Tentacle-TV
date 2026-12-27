//! LES REPLIS d'un téléphone : un film que son lecteur ne lit pas passe à l'autre lecteur, puis à une conversion que tout
//! lecteur lit. Le bureau n'en a pas : son échec se dit.

use super::order::PlayerEngine;
use super::report::PlayerFault;
use super::seat::Seat;
use super::setup::PlayerDevice;
use super::state::Session;

impl Session {
    /// Un repli, s'il en reste un pour cet échec : l'autre lecteur après une lecture directe, puis une conversion.
    /// Une conversion qui échoue à son tour descend d'un palier : redemandée telle quelle, Jellyfin rendrait la même.
    fn next_fall(&mut self) -> bool {
        // Une télé n'a pas d'autre lecteur, et son flux est déjà une conversion.
        if !matches!(self.setup.device, PlayerDevice::Mobile { .. }) || self.engine.cast || self.engine.falls >= 2 {
            return false;
        }
        self.engine.falls += 1;
        let direct = self.stream.as_ref().is_some_and(|stream| stream.is_direct_play);
        if direct && let Some(other) = self.engine.other() {
            self.engine.forced = Some(other);
            return true;
        }
        self.convert_instead(direct);
        true
    }

    fn convert_instead(&mut self, direct: bool) {
        if !direct && let Some(lighter) = self.lighter() {
            self.pick_quality(&lighter);
        }
        self.engine.convert = true;
        // Une conversion se lit partout : par le lecteur du système.
        self.engine.forced = Some(PlayerEngine::System);
    }
}

impl Seat {
    /// Un échec du lecteur que l'on peut contourner, sans rien demander à personne. Jamais pour un titre gardé, ni pour
    /// une ouverture remplacée ; jamais au bureau, où l'échec se dit.
    pub(super) fn fall_back(&self, fault: &PlayerFault) -> bool {
        let at = self.with(|session| {
            let told = matches!(fault, PlayerFault::Replaced | PlayerFault::MissingFile);
            if told || session.kept.is_some() || session.outage_silences() || !session.next_fall() {
                return None;
            }
            Some(session.resting_place())
        });
        let Some(at) = at.flatten() else { return false };
        log::info!("[lecteur] lecture en échec : un autre chemin est essayé");
        self.reopen(at);
        true
    }

    /// Rien ne s'est chargé, sans que personne ne dise pourquoi : une conversion, si aucun repli n'a déjà été tenté.
    pub(super) fn fall_to_conversion(&self) -> bool {
        let at = self.with(|session| {
            if session.kept.is_some() || session.engine.cast || session.engine.falls > 0 {
                return None;
            }
            session.engine.falls += 1;
            let direct = session.stream.as_ref().is_some_and(|stream| stream.is_direct_play);
            session.convert_instead(direct);
            Some(session.resting_place())
        });
        let Some(at) = at.flatten() else { return false };
        log::info!("[lecteur] rien ne s'est chargé : une conversion est demandée");
        self.reopen(at);
        true
    }
}
