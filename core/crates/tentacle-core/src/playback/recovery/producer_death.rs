//! La mort du PRODUCTEUR de PrismCore (le remuxeur qui fabrique le flux local
//! d'une lecture directe sur Apple TV), lue par la reprise.
//!
//! Portage à l'identique de `player/producerDeath.ts` (tv-core). AVPlayer ne
//! la dit jamais : il relance ses segments sans fin (mesuré : 404 ou -1004
//! rejoués, l'élément n'échoue pas). On ne voit qu'un arrêt ; l'état du
//! producteur (`PrismBridge.status`) dit s'il repartira :
//! - `failed` : il a levé (un DTS reculé refusé par le muxeur…) — rien ne
//!   sera plus produit. Une relance NEUVE ; s'il remeurt au même endroit, le
//!   fichier y bloque la lecture directe : le chemin serveur, à la position ;
//! - vivant : une source coupée ou en 503 ne le tue pas, il réessaie (plus de
//!   4 min 30 mesurées) et repart au retour — c'est l'affaire de la sonde ;
//! - inconnu : la session a été stoppée ou remplacée — rien à conclure.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::playback_recovery::{PROBE_EVERY_MS, STALL_GRACE_MS};

/// Ce que rend `PrismBridge.status` (les champs lus ici).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProducerStatus {
    pub known: bool,
    pub failed: bool,
}

/// Une mort relevée : sur quelle session, à quelle position.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProducerDeath {
    #[serde(rename = "gen")]
    pub generation: f64,
    pub at: f64,
}

/// « Au même endroit » : la mort précédente à moins de tant de la position.
pub const SAME_PLACE_S: f64 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProducerAction {
    None,
    Restart,
    ServerPath,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProducerCheckInput {
    pub prism_core: bool,
    pub now: f64,
    pub stalled_since: Option<f64>,
    pub last_check_at: Option<f64>,
    pub restarting: bool,
}

/// Lire l'état du producteur ? Un arrêt sur le flux LOCAL, passé la même
/// grâce que la reprise, une lecture au plus par période de sonde, rien
/// pendant une relance.
pub fn should_check_producer(input: &ProducerCheckInput) -> bool {
    if !input.prism_core || input.restarting {
        return false;
    }
    let Some(stalled_since) = input.stalled_since else {
        return false;
    };
    if input.now - stalled_since < STALL_GRACE_MS {
        return false;
    }
    input.last_check_at.is_none_or(|at| input.now - at >= PROBE_EVERY_MS)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProducerDeathInput {
    pub status: Option<ProducerStatus>,
    pub position: f64,
    pub previous: Option<ProducerDeath>,
}

/// Que faire de ce que dit le producteur, à cette position, après cette mort-là ?
pub fn decide_producer_death(input: &ProducerDeathInput) -> ProducerAction {
    if !input.status.is_some_and(|status| status.known && status.failed) {
        return ProducerAction::None;
    }
    match input.previous {
        Some(previous) if (input.position - previous.at).abs() <= SAME_PLACE_S => ProducerAction::ServerPath,
        _ => ProducerAction::Restart,
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    const T: f64 = 1_000_000.0;
    const DEAD: Option<ProducerStatus> = Some(ProducerStatus {
        known: true,
        failed: true,
    });

    fn stalled() -> ProducerCheckInput {
        ProducerCheckInput {
            prism_core: true,
            now: T,
            stalled_since: Some(T - STALL_GRACE_MS),
            last_check_at: None,
            restarting: false,
        }
    }

    #[test]
    fn a_stall_on_the_local_stream_past_the_grace_is_read_once_per_probe_period() {
        assert!(should_check_producer(&stalled()));
        let checks = [
            ProducerCheckInput {
                prism_core: false,
                ..stalled()
            },
            ProducerCheckInput {
                stalled_since: None,
                ..stalled()
            },
            ProducerCheckInput {
                stalled_since: Some(T - STALL_GRACE_MS + 1.0),
                ..stalled()
            },
            ProducerCheckInput {
                restarting: true,
                ..stalled()
            },
            ProducerCheckInput {
                last_check_at: Some(T - PROBE_EVERY_MS + 1.0),
                ..stalled()
            },
        ];
        assert!(checks.iter().all(|check| !should_check_producer(check)));
        let due = ProducerCheckInput {
            last_check_at: Some(T - PROBE_EVERY_MS),
            ..stalled()
        };
        assert!(should_check_producer(&due));
    }

    #[test]
    fn a_first_death_restarts_and_a_death_at_the_same_place_takes_the_server_path() {
        let death = |status, position, previous: Option<f64>| {
            decide_producer_death(&ProducerDeathInput {
                status,
                position,
                previous: previous.map(|at| ProducerDeath { generation: 1.0, at }),
            })
        };
        let alive = Some(ProducerStatus {
            known: true,
            failed: false,
        });
        assert_eq!(death(None, 600.0, None), ProducerAction::None);
        assert_eq!(death(alive, 600.0, None), ProducerAction::None);
        assert_eq!(death(DEAD, 600.0, None), ProducerAction::Restart);
        assert_eq!(
            death(DEAD, 600.0 + SAME_PLACE_S, Some(600.0)),
            ProducerAction::ServerPath
        );
        assert_eq!(
            death(DEAD, 600.0 + SAME_PLACE_S + 1.0, Some(600.0)),
            ProducerAction::Restart
        );
    }

    #[derive(Deserialize)]
    struct Input {
        check: ProducerCheckInput,
        death: ProducerDeathInput,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.producerDeath.cases.json");
        assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
        for case in cases {
            let actual = json!({
                "check": should_check_producer(&case.input.check),
                "action": decide_producer_death(&case.input.death),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
