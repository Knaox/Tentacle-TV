//! OÙ mpv ATTERRIT sur un HLS de Jellyfin, et comment l'y faire arriver — portage de
//! `apps/web/src/hooks/mpvSeekLanding.ts` (le bureau de référence).
//!
//! La playlist annonce le segment N à N × 3 s, mais le ffmpeg relancé pour le produire part de
//! l'image clé VOISINE : `seek 100 absolute` → première image à 102,060 s (mesuré le 16/09/2026).
//! `hr-seek-demuxer-offset` fait reculer le démuxeur de tant de secondes avant la cible, puis mpv
//! décode et jette jusqu'à elle : avec 12 s, `seek 100` → 100,017 s. En lecture directe, rien : les
//! seeks précis de mpv y sont déjà exacts.
//!
//! Sans ce recul (bureau GPUI jusqu'au 04/12, K-11 de la vague 4K), un lecteur TRANSCODÉ en séance
//! Watch Together atterrissait 0,7 s après chaque cible de la salle ; la salle, en pause, le recalait
//! dès 40 ms d'écart, et il retombait au même endroit — une spirale sans fin.
//!
//! Un atterrissage encore en retard (images clés plus rares) élargit le recul de ce retard plus une
//! marge, jusqu'à 30 s, et refait le seek une fois (`decide`).

/// Recul initial du démuxeur sur un flux HLS (secondes).
pub const HLS_SEEK_BACKOFF_S: f64 = 12.0;
/// Recul maximal : au-delà, on décode plus qu'on ne regarde.
pub const HLS_SEEK_BACKOFF_MAX_S: f64 = 30.0;
/// Marge ajoutée au retard mesuré quand on élargit le recul (secondes).
pub const SEEK_BACKOFF_MARGIN_S: f64 = 3.0;
/// Retard toléré à l'atterrissage (secondes) : un atterrissage d'image clé se compte en secondes.
pub const SEEK_LATE_TOLERANCE_S: f64 = 0.75;
/// Reprises d'un même seek après un atterrissage en retard.
pub const SEEK_RELANDINGS_MAX: u32 = 1;

/// L'option de mpv qui porte le recul.
pub const BACKOFF_OPTION: &str = "hr-seek-demuxer-offset";

/// Le recul à poser avant d'ouvrir une source — à CHAQUE ouverture : une option de mpv survit au
/// fichier, une lecture directe après un transcodage doit retrouver zéro.
pub fn initial_backoff_s(is_hls: bool) -> f64 {
    if is_hls { HLS_SEEK_BACKOFF_S } else { 0.0 }
}

/// Ce qu'un atterrissage dit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Landing {
    Landed,
    /// En retard de `late_s` : le recul à retenir, et s'il faut refaire le seek.
    Late {
        late_s: f64,
        backoff_s: f64,
        reseek: bool,
    },
}

/// L'atterrissage d'un seek vers `target_s`, arrivé à `landed_s`, avec le recul `backoff_s` en
/// vigueur ; `relandings` : reprises déjà faites pour ce seek (`decideSeekLanding`).
pub fn decide(target_s: f64, landed_s: f64, backoff_s: f64, is_hls: bool, relandings: u32) -> Landing {
    let late_s = landed_s - target_s;
    if !is_hls || !late_s.is_finite() || late_s <= SEEK_LATE_TOLERANCE_S {
        return Landing::Landed;
    }
    let backoff = HLS_SEEK_BACKOFF_MAX_S.min((backoff_s + late_s + SEEK_BACKOFF_MARGIN_S).ceil());
    Landing::Late {
        late_s,
        backoff_s: backoff,
        reseek: relandings < SEEK_RELANDINGS_MAX && backoff > backoff_s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hls_opens_with_twelve_seconds_of_backoff_and_a_direct_file_with_none() {
        assert_eq!(initial_backoff_s(true), 12.0);
        assert_eq!(initial_backoff_s(false), 0.0);
    }

    #[test]
    fn a_landing_within_the_tolerance_or_outside_hls_is_landed() {
        assert_eq!(decide(100.0, 100.017, 12.0, true, 0), Landing::Landed);
        assert_eq!(decide(100.0, 100.75, 12.0, true, 0), Landing::Landed);
        assert_eq!(decide(100.0, 102.06, 0.0, false, 0), Landing::Landed);
        assert_eq!(decide(100.0, 98.0, 12.0, true, 0), Landing::Landed, "en avance : rien");
    }

    #[test]
    fn a_late_landing_widens_the_backoff_and_reseeks_once() {
        assert_eq!(
            decide(100.0, 102.06, 12.0, true, 0),
            Landing::Late {
                late_s: 102.06 - 100.0,
                backoff_s: 18.0,
                reseek: true
            }
        );
        assert!(matches!(
            decide(100.0, 102.06, 18.0, true, 1),
            Landing::Late { reseek: false, .. }
        ));
        // Le plafond : 30 s, et plus de reprise quand le recul ne grandit plus.
        assert!(matches!(
            decide(100.0, 120.0, 30.0, true, 0),
            Landing::Late {
                backoff_s: 30.0,
                reseek: false,
                ..
            }
        ));
    }
}
