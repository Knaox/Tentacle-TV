//! Ce qu'un lecteur fait quand Jellyfin REVIENT d'une panne — la même règle
//! pour les six lecteurs (web et webOS, bureau mpv, mobile, Apple TV, Android TV).
//!
//! Portage à l'identique de `player/jellyfinReturn.ts` (shared). Le retour
//! est TRANSPARENT : une lecture qui a tenu sur sa réserve continue, sans rien
//! recharger — le serveur Tentacle redit lui-même la lecture à Jellyfin, et le
//! lecteur reprend son flux là où sa réserve s'arrête (mpv se reconnecte,
//! hls.js redemande le segment suivant).
//!
//! Le flux ne se rouvre (même position, mêmes pistes, nouvelle session) que
//! s'il le FAUT :
//!  - la lecture n'avait pas démarré (la négociation est morte avec Jellyfin) ;
//!  - le lecteur a perdu son flux PENDANT la panne (erreur tue alors) ;
//!  - le moteur a perdu son flux SANS le dire (`streamLost`) : mpv, quand
//!    ffmpeg abandonne pendant la panne, finit son flux en avance et jouerait
//!    sa réserve jusqu'à une fausse « fin du film » (`mpv_stream_lost`) ;
//!  - après le retour, une erreur, ou une image arrêtée plus de
//!    `RETURN_STALL_MS` : une fois par retour, pendant `RETURN_WATCH_MS` —
//!    au-delà, une erreur est un vrai problème, diagnostiqué.
//!
//! Fait mesuré, à garder : toute sonde « Jellyfin est revenu » exige l'`Id`
//! de `/System/Info/Public` — le serveur d'attente de 10.11 rend un 200 sans
//! `Id` pendant son démarrage.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::js_max;

/// Après un retour, ce qui casse est encore mis sur le compte de la panne (la
/// réserve de mpv tient 30 s, celle d'un navigateur bien plus).
pub const RETURN_WATCH_MS: f64 = 180_000.0;
/// Une image arrêtée après le retour : le temps laissé au lecteur pour se
/// reconnecter seul, avant de rouvrir.
pub const RETURN_STALL_MS: f64 = 5_000.0;
/// Une fin de flux à plus de tant de la durée n'est pas la fin du film.
pub const PREMATURE_EOF_MARGIN_S: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum JellyfinReturnAction {
    Resume,
    Reopen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct JellyfinReturnInput {
    pub started: bool,
    pub failed_during_outage: bool,
    /// Le moteur a perdu son flux sans erreur (`mpv_stream_lost`).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub stream_lost: Option<bool>,
}

pub fn decide_jellyfin_return(input: &JellyfinReturnInput) -> JellyfinReturnAction {
    if !input.started || input.failed_during_outage || input.stream_lost == Some(true) {
        JellyfinReturnAction::Reopen
    } else {
        JellyfinReturnAction::Resume
    }
}

/// Ce que mpv dit de son flux (`demuxer-cache-state` et `duration`, même
/// ligne de temps).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MpvStreamLostInput {
    pub transcoding: bool,
    pub cache_eof: Option<bool>,
    pub cache_end_s: Option<f64>,
    pub duration_s: Option<f64>,
}

/// mpv a-t-il perdu son flux pendant la panne ? Mesuré (banc du 2026-10-06,
/// Jellyfin redémarré) : sur un transcodage HLS, le démultiplexeur de ffmpeg
/// reçoit des 503 et SAUTE tous les segments restants en quelques secondes,
/// puis s'arrête — mpv joue sa réserve et sort sur une fausse fin du film. En
/// lecture directe, la reconnexion de ffmpeg (≈ 30 s) peut s'épuiser de même.
///
/// Un transcodage est donc TOUJOURS réputé perdu : le saut des segments peut
/// courir encore au retour de Jellyfin, et mpv sauterait du contenu sans
/// aucune fin prématurée à voir. Une lecture directe ne l'est que si l'état
/// du cache le montre : flux fini AVANT la fin. Sans état du cache, gardée.
pub fn mpv_stream_lost(input: &MpvStreamLostInput) -> bool {
    if input.transcoding {
        return true;
    }
    let (Some(true), Some(cache_end_s), Some(duration_s)) = (input.cache_eof, input.cache_end_s, input.duration_s)
    else {
        return false;
    };
    if duration_s <= 0.0 {
        return false;
    }
    cache_end_s < duration_s - PREMATURE_EOF_MARGIN_S
}

/// La fenêtre d'après-retour est-elle encore ouverte ?
pub fn within_return_watch(now: f64, returned_at: Option<f64>) -> bool {
    returned_at.is_some_and(|returned_at| now - returned_at < RETURN_WATCH_MS)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ReturnStallInput {
    /// Gardé du TypeScript : la règle ne le lit pas.
    pub now: f64,
    pub returned_at: Option<f64>,
    pub stalled_since: Option<f64>,
    pub reopened: bool,
}

/// Une image arrêtée après le retour : quand rouvrir ? `None` : jamais (hors
/// fenêtre, ou déjà rouvert pour ce retour). L'attente court depuis le plus
/// tardif de l'arrêt et du retour : un lecteur arrêté PENDANT la panne a lui
/// aussi droit à sa reconnexion.
pub fn return_stall_deadline(input: &ReturnStallInput) -> Option<f64> {
    if input.reopened {
        return None;
    }
    let (Some(stalled_since), Some(returned_at)) = (input.stalled_since, input.returned_at) else {
        return None;
    };
    let deadline = js_max(stalled_since, returned_at) + RETURN_STALL_MS;
    (deadline - returned_at < RETURN_WATCH_MS).then_some(deadline)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    fn ret(started: bool, failed_during_outage: bool, stream_lost: Option<bool>) -> JellyfinReturnInput {
        JellyfinReturnInput {
            started,
            failed_during_outage,
            stream_lost,
        }
    }

    #[test]
    fn a_playback_that_held_on_its_reserve_goes_on_without_reloading() {
        assert_eq!(
            decide_jellyfin_return(&ret(true, false, None)),
            JellyfinReturnAction::Resume
        );
        assert_eq!(
            decide_jellyfin_return(&ret(true, false, Some(false))),
            JellyfinReturnAction::Resume
        );
    }

    #[test]
    fn the_stream_reopens_when_it_never_started_or_died_during_the_outage() {
        assert_eq!(
            decide_jellyfin_return(&ret(false, false, None)),
            JellyfinReturnAction::Reopen
        );
        assert_eq!(
            decide_jellyfin_return(&ret(true, true, None)),
            JellyfinReturnAction::Reopen
        );
        assert_eq!(
            decide_jellyfin_return(&ret(true, false, Some(true))),
            JellyfinReturnAction::Reopen
        );
    }

    #[test]
    fn a_stalled_picture_gets_its_delay_from_the_later_of_stall_and_return() {
        let stall = |stalled_since, reopened| ReturnStallInput {
            now: 0.0,
            returned_at: Some(1000.0),
            stalled_since,
            reopened,
        };
        assert_eq!(
            return_stall_deadline(&stall(Some(4000.0), false)),
            Some(4000.0 + RETURN_STALL_MS)
        );
        assert_eq!(
            return_stall_deadline(&stall(Some(200.0), false)),
            Some(1000.0 + RETURN_STALL_MS)
        );
        assert_eq!(return_stall_deadline(&stall(Some(2000.0), true)), None);
        assert_eq!(return_stall_deadline(&stall(None, false)), None);
        assert_eq!(
            return_stall_deadline(&stall(Some(1000.0 + RETURN_WATCH_MS), false)),
            None
        );
    }

    #[test]
    fn mpv_direct_play_is_lost_only_when_the_stream_ended_before_the_end() {
        let mpv = |transcoding, cache_eof, cache_end_s, duration_s| MpvStreamLostInput {
            transcoding,
            cache_eof,
            cache_end_s,
            duration_s,
        };
        assert!(mpv_stream_lost(&mpv(true, None, None, None)));
        assert!(mpv_stream_lost(&mpv(false, Some(true), Some(300.0), Some(600.0))));
        // Tout le fichier en cache (mesuré : 545 s d'avance) : la vraie fin, gardée.
        assert!(!mpv_stream_lost(&mpv(false, Some(true), Some(599.9), Some(600.0))));
        assert!(!mpv_stream_lost(&mpv(false, Some(false), Some(300.0), Some(600.0))));
        assert!(!mpv_stream_lost(&mpv(false, None, None, None)));
    }

    #[derive(Deserialize)]
    struct Watch {
        now: f64,
        #[serde(rename = "returnedAt")]
        returned_at: Option<f64>,
    }

    #[derive(Deserialize)]
    struct Input {
        ret: JellyfinReturnInput,
        mpv: MpvStreamLostInput,
        watch: Watch,
        stall: ReturnStallInput,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.jellyfinReturn.cases.json");
        assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let actual = json!({
                "action": decide_jellyfin_return(&input.ret),
                "streamLost": mpv_stream_lost(&input.mpv),
                "within": within_return_watch(input.watch.now, input.watch.returned_at),
                "deadline": return_stall_deadline(&input.stall),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
