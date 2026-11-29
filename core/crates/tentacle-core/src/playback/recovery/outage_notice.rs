//! Le message d'une panne de Jellyfin, TEMPORAIRE : rien hors panne ni
//! pendant la reprise ; rien pour l'occasion dont le compte à rebours est
//! fini — un autre état de Jellyfin, ou la panne devenue longue, le refont
//! paraître.
//!
//! Portage à l'identique de `playback/outageNotice.ts` (api-client).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::outage_copy::{
    JellyfinOutageCopy, PlaybackJellyfinHealthState, jellyfin_outage_copy, outage_notice_duration_ms,
    outage_notice_occasion,
};
use super::outage_view::PlaybackOutagePhase;
use crate::playback::js_number::js_number_string;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OutageNoticeModel {
    pub copy: JellyfinOutageCopy,
    pub state: PlaybackJellyfinHealthState,
    /// La panne dure : « ne répond toujours pas », avec « Réessayer ».
    pub long: bool,
    /// Change à chaque nouvelle occasion : la clé du message (et de son compte à rebours).
    pub occasion: String,
    /// La durée de son compte à rebours.
    pub duration_ms: f64,
}

/// `phase`, `state`, `recoveries` : ceux de la vue (`PlaybackOutageView`) ;
/// `done_occasion` : l'occasion dont le compte à rebours est fini.
pub fn outage_notice_of(
    phase: PlaybackOutagePhase,
    state: PlaybackJellyfinHealthState,
    recoveries: f64,
    done_occasion: Option<&str>,
) -> Option<OutageNoticeModel> {
    if phase != PlaybackOutagePhase::Outage && phase != PlaybackOutagePhase::Long {
        return None;
    }
    let long = phase == PlaybackOutagePhase::Long;
    // L'occasion appartient à UNE panne (`recoveries` : le nombre de retours) :
    // mesuré au simulateur, « redémarre » ne reparaissait plus à la panne
    // suivante, le lecteur resté monté le croyait déjà dit.
    let occasion = format!(
        "{}:{}",
        js_number_string(recoveries),
        outage_notice_occasion(state, long)
    );
    if done_occasion == Some(occasion.as_str()) {
        return None;
    }
    let copy = jellyfin_outage_copy(state, long)?;
    Some(OutageNoticeModel {
        copy,
        state,
        long,
        occasion,
        duration_ms: outage_notice_duration_ms(long),
    })
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::outage_copy::{LONG_OUTAGE_NOTICE_MS, OUTAGE_NOTICE_MS};
    use crate::playback::recovery::parity_json::assert_same_json;

    use PlaybackJellyfinHealthState::{Down, Restarting, Starting, Up};
    use PlaybackOutagePhase::{Long, Outage};

    #[test]
    fn nothing_outside_an_outage_nor_during_the_recovery() {
        assert_eq!(outage_notice_of(PlaybackOutagePhase::None, Up, 0.0, None), None);
        assert_eq!(outage_notice_of(PlaybackOutagePhase::Recovering, Up, 1.0, None), None);
    }

    #[test]
    fn an_outage_has_its_title_and_countdown_and_a_long_one_a_longer_countdown() {
        let short = outage_notice_of(Outage, Restarting, 0.0, None).expect("un message");
        assert_eq!(short.copy.title_key, "player:jellyfinOutage.restarting");
        assert_eq!(short.duration_ms, OUTAGE_NOTICE_MS);
        assert_eq!(short.occasion, "0:restarting:short");
        let long = outage_notice_of(Long, Down, 0.0, None).expect("un message");
        assert!(long.long);
        assert_eq!(long.duration_ms, LONG_OUTAGE_NOTICE_MS);
    }

    #[test]
    fn once_dismissed_it_only_returns_on_the_next_occasion() {
        let first = outage_notice_of(Outage, Restarting, 0.0, None).expect("un message");
        assert_eq!(outage_notice_of(Outage, Restarting, 0.0, Some(&first.occasion)), None);
        let next = outage_notice_of(Outage, Starting, 0.0, Some(&first.occasion)).expect("un autre état");
        assert!(outage_notice_of(Outage, Restarting, 0.0, Some(&next.occasion)).is_some());
        assert!(outage_notice_of(Long, Starting, 0.0, Some(&next.occasion)).is_some());
    }

    #[test]
    fn a_new_outage_says_each_state_again() {
        let first = outage_notice_of(Outage, Starting, 0.0, None).expect("un message");
        assert_eq!(outage_notice_of(Outage, Starting, 0.0, Some(&first.occasion)), None);
        assert!(outage_notice_of(Outage, Starting, 1.0, Some(&first.occasion)).is_some());
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        phase: PlaybackOutagePhase,
        state: PlaybackJellyfinHealthState,
        recoveries: f64,
        done_occasion: Option<String>,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.outageNotice.cases.json");
        assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let actual = outage_notice_of(
                input.phase,
                input.state,
                input.recoveries,
                input.done_occasion.as_deref(),
            );
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
