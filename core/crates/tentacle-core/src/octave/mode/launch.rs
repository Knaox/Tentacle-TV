//! La règle du LANCEMENT en Octave — `octave/mode/octaveLaunch.ts` : ce que
//! l'application décide AVANT sa première image quand elle s'ouvre sur la musique.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::startup::OctaveAvailabilityState;
use crate::octave::js;

/// La dernière disponibilité d'Octave connue, par serveur ET par compte (aucun secret).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OctaveLaunchMirror {
    /// `<serveur>|<compte>` — l'identité de la session gardée (profil compris).
    pub owner: String,
    pub available: bool,
}

/// Le miroir gardé, lu sans jamais lever (`parseOctaveLaunchMirror`).
pub fn parse_octave_launch_mirror(raw: Option<&str>) -> Option<OctaveLaunchMirror> {
    let parsed: Value = serde_json::from_str(raw?).ok()?;
    Some(OctaveLaunchMirror {
        owner: js::text(parsed.get("owner"))?.to_owned(),
        available: parsed.get("available")?.as_bool()?,
    })
}

/// Le lancement se fait-il dans Octave ? (`owner` : `None` sans session.) Un
/// miroir absent vaut « disponible » : la réponse du serveur tranche ensuite.
pub fn launches_in_octave(wants_octave: bool, owner: Option<&str>, mirror: Option<&OctaveLaunchMirror>) -> bool {
    let Some(owner) = owner.filter(|_| wants_octave) else {
        return false;
    };
    !mirror.is_some_and(|mirror| mirror.owner == owner && !mirror.available)
}

/// La disponibilité qui décide de la page d'arrivée : celle du serveur dès
/// qu'elle est établie ; avant, le miroir si Octave y était disponible.
pub fn launch_availability(
    fresh: OctaveAvailabilityState,
    owner: Option<&str>,
    mirror: Option<&OctaveLaunchMirror>,
) -> OctaveAvailabilityState {
    if fresh.settled {
        return fresh;
    }
    let mirrored = owner.is_some_and(|owner| mirror.is_some_and(|mirror| mirror.owner == owner && mirror.available));
    if mirrored {
        return OctaveAvailabilityState {
            available: true,
            settled: true,
        };
    }
    fresh
}
