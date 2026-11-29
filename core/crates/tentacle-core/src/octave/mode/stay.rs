//! Le mode est une donnée de l'APPAREIL — `octave/mode/octaveStay.ts`. Seuls
//! l'utilisateur et une absence ÉTABLIE par le serveur l'éteignent : une PANNE
//! n'est jamais une absence (appareil hors ligne, `/api/config` fini sans
//! avoir répondu, statut de la musique en erreur).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::startup::OctaveAvailabilityState;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OctaveModeFacts {
    /// La disponibilité telle que le serveur la dit.
    pub fresh: OctaveAvailabilityState,
    /// Le statut de la musique est en erreur (panne).
    pub failed: bool,
    /// `/api/config` a RÉPONDU : une requête finie en échec ne compte pas.
    pub config_known: bool,
    /// L'appareil est hors ligne (mode manuel, ou serveur injoignable).
    pub offline: bool,
    /// Le miroir du lancement dit Octave disponible pour cette identité.
    #[serde(default)]
    pub mirror_available: bool,
}

/// L'absence d'Octave est-elle un FAIT dit par un serveur qui a répondu ?
pub fn octave_absence_established(facts: &OctaveModeFacts) -> bool {
    if facts.offline || facts.failed || !facts.config_known {
        return false;
    }
    facts.fresh.settled && !facts.fresh.available
}

/// La porte d'un écran d'Octave déjà ouvert : « open », « wait » ou « leave ».
pub fn octave_stay_verdict(facts: &OctaveModeFacts) -> &'static str {
    if facts.fresh.available {
        return "open";
    }
    // Hors ligne, panne : on reste — la musique gardée s'y montre.
    if facts.offline || facts.failed {
        return "open";
    }
    if octave_absence_established(facts) {
        return "leave";
    }
    // Configuration finie sans réponse : une panne, comme le hors ligne.
    if facts.fresh.settled && !facts.config_known {
        return "open";
    }
    if facts.mirror_available { "open" } else { "wait" }
}

/// La valeur à retenir dans le miroir du lancement ; `None` : rien (pas de
/// réponse établie, ou une panne).
pub fn octave_mirror_note(facts: &OctaveModeFacts) -> Option<bool> {
    if facts.offline || facts.failed || !facts.config_known || !facts.fresh.settled {
        return None;
    }
    Some(facts.fresh.available)
}

/// La bascule Tentacle → Octave se montre-t-elle ? En ligne, la réponse du
/// serveur ; hors ligne (ou configuration en panne), le miroir.
pub fn octave_switch_shown(facts: &OctaveModeFacts) -> bool {
    if facts.fresh.available {
        return true;
    }
    if facts.offline || facts.failed || !facts.config_known {
        return facts.mirror_available;
    }
    false
}
