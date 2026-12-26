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
    /// Octave joue : le son avance, ni en attente ni en échec.
    pub music: bool,
}

/// Ce tour de la sonde périodique part-il ? En ligne, la musique sonde par ses propres requêtes ; hors ligne, la sonde
/// continue, app derrière comprise : c'est elle qui voit le serveur revenir pendant l'écoute.
pub fn periodic_probe_due(quiet: ProbeQuiet, app_behind: bool, online: bool) -> bool {
    if quiet.kept_video {
        return false;
    }
    if quiet.music {
        return !online;
    }
    !app_behind
}

#[cfg(test)]
mod tests {
    use super::{ProbeQuiet, periodic_probe_due};

    const NOTHING: ProbeQuiet = ProbeQuiet {
        kept_video: false,
        music: false,
    };

    #[test]
    fn at_rest_it_probes_in_front_and_never_behind() {
        for online in [true, false] {
            assert!(periodic_probe_due(NOTHING, false, online));
            assert!(!periodic_probe_due(NOTHING, true, online));
        }
    }

    #[test]
    fn a_kept_video_silences_everything() {
        let quiet = ProbeQuiet {
            kept_video: true,
            music: true,
        };
        for (behind, online) in [(false, true), (false, false), (true, false)] {
            assert!(!periodic_probe_due(quiet, behind, online));
        }
    }

    #[test]
    fn music_silences_it_online_only_even_with_the_app_behind() {
        let quiet = ProbeQuiet { music: true, ..NOTHING };
        assert!(!periodic_probe_due(quiet, false, true));
        assert!(periodic_probe_due(quiet, false, false));
        assert!(periodic_probe_due(quiet, true, false), "l'écoute continue derrière");
    }
}
