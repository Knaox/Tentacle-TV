//! QUAND LA SONDE PÉRIODIQUE SE TAIT — portage de `probeQuiet.ts` (mobile), avec l'app derrière en plus.
//!
//! Une sonde, ce sont deux requêtes : en 4G, un réveil du modem toutes les dix secondes et il ne s'endort jamais.
//! Seule la sonde PÉRIODIQUE se tait : le retour devant, un changement de réseau, une requête en échec ou un geste de
//! l'utilisateur sondent toujours.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Ce qui joue sur l'appareil, dit par la plateforme (`connectivity/quiet`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProbeQuiet {
    /// Une vidéo GARDÉE joue : elle ne doit rien au réseau.
    pub kept_video: bool,
}

/// Ce tour de la sonde périodique part-il ? `music` : le son d'Octave avance, ni en attente ni en échec — le moteur le sait
/// seul (`octave/listening`). En ligne, la musique sonde par ses propres requêtes ; hors ligne, la sonde
/// continue, app derrière comprise : c'est elle qui voit le serveur revenir pendant l'écoute.
pub fn periodic_probe_due(quiet: ProbeQuiet, music: bool, app_behind: bool, online: bool) -> bool {
    if quiet.kept_video {
        return false;
    }
    if music {
        return !online;
    }
    !app_behind
}

#[cfg(test)]
mod tests {
    use super::{ProbeQuiet, periodic_probe_due};

    const NOTHING: ProbeQuiet = ProbeQuiet { kept_video: false };

    #[test]
    fn at_rest_it_probes_in_front_and_never_behind() {
        for online in [true, false] {
            assert!(periodic_probe_due(NOTHING, false, false, online));
            assert!(!periodic_probe_due(NOTHING, false, true, online));
        }
    }

    #[test]
    fn a_kept_video_silences_everything() {
        let quiet = ProbeQuiet { kept_video: true };
        for (behind, online) in [(false, true), (false, false), (true, false)] {
            assert!(!periodic_probe_due(quiet, true, behind, online));
        }
    }

    #[test]
    fn music_silences_it_online_only_even_with_the_app_behind() {
        assert!(!periodic_probe_due(NOTHING, true, false, true));
        assert!(periodic_probe_due(NOTHING, true, false, false));
        assert!(
            periodic_probe_due(NOTHING, true, true, false),
            "l'écoute continue derrière"
        );
    }
}
