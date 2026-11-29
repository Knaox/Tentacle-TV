//! Ce que la porte rend des pannes et de la connectivité (`library.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::connectivity::{
    ConnectivityCase, ConnectivityCopy, ConnectivityNoticeModel, connectivity_case_of, connectivity_copy,
    connectivity_notice_of, next_connectivity_episode,
};
use super::machine::{HealthAction, HealthInput, HealthMachine};
use super::outage::{
    JellyfinHealth, JellyfinHealthState, OutagePhase, OutageView, outage_view, receive_jellyfin_health,
    veil_yields_to_player,
};
use super::probe::{ProbeVerdict, classify_auth_probe, classify_probe};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum HealthIntent {
    /// La cause d'une sonde, rendue en cas et en mots.
    #[serde(rename = "connectivityCase")]
    ConnectivityCase {
        #[ts(optional = nullable)]
        reason: Option<String>,
        /// Le cas à dire quand la cause ne dit rien (le mobile et la TV, hors ligne : le serveur).
        #[serde(default)]
        #[ts(optional = nullable)]
        fallback: Option<ConnectivityCase>,
    },
    /// Le message temporaire d'un passage hors ligne.
    #[serde(rename = "connectivityNotice", rename_all = "camelCase")]
    ConnectivityNotice {
        offline_auto: bool,
        #[ts(optional = nullable)]
        reason: Option<String>,
        #[ts(type = "number")]
        episode: i64,
        #[ts(optional = nullable)]
        done_occasion: Option<String>,
    },
    /// Le compteur des passages hors ligne.
    #[serde(rename = "connectivityEpisode", rename_all = "camelCase")]
    ConnectivityEpisode {
        #[ts(type = "number")]
        episode: i64,
        was_offline_auto: bool,
        is_offline_auto: bool,
    },
    /// L'état de santé de Jellyfin après une annonce du serveur.
    #[serde(rename = "jellyfinHealthReceived")]
    JellyfinHealthReceived {
        health: JellyfinHealth,
        state: JellyfinHealthState,
        since: f64,
        now: f64,
    },
    /// Ce qu'un lecteur fait de l'état de santé de Jellyfin.
    #[serde(rename = "outageView", rename_all = "camelCase")]
    OutageView {
        health: JellyfinHealth,
        now: f64,
        #[ts(optional = nullable)]
        clock_offset_ms: Option<f64>,
    },
    /// Le voile « serveur injoignable » cède-t-il au message du lecteur ?
    #[serde(rename = "veilYieldsToPlayer", rename_all = "camelCase")]
    VeilYieldsToPlayer {
        player_open: bool,
        #[ts(optional = nullable)]
        reason: Option<String>,
        phase: OutagePhase,
    },
    /// La santé de Jellyfin au fil de ce qui lui arrive, depuis un départ
    /// « tout va bien » à `start` : l'état après chaque pas, et ce qu'il
    /// faut faire ensuite.
    #[serde(rename = "jellyfinHealthMachine")]
    JellyfinHealthMachine {
        #[ts(type = "number")]
        start: i64,
        steps: Vec<HealthMachineStep>,
    },
    /// Le verdict d'une sonde de Jellyfin : `/System/Info/Public` (avec son
    /// corps), ou la deuxième preuve, authentifiée (sans corps).
    #[serde(rename = "jellyfinProbe")]
    JellyfinProbe {
        status: i32,
        #[ts(optional = nullable)]
        body: Option<String>,
    },
}

/// Un pas de la machine de santé : l'heure, et ce qui arrive.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HealthMachineStep {
    #[ts(type = "number")]
    pub now: i64,
    pub input: HealthInput,
}

/// La machine après un pas.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HealthMachineView {
    pub state: JellyfinHealthState,
    #[ts(type = "number")]
    pub since: i64,
    pub action: HealthAction,
}

/// Le cas d'une cause, et ses mots ; `null` : rien à dire.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConnectivityCaseView {
    pub kind: Option<ConnectivityCase>,
    pub copy: Option<ConnectivityCopy>,
}

/// L'état après une annonce ; `changed` faux : même état, personne n'est prévenu.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JellyfinHealthReceived {
    pub health: JellyfinHealth,
    pub changed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum HealthAnswer {
    #[serde(rename = "connectivityCase")]
    ConnectivityCase(ConnectivityCaseView),
    #[serde(rename = "connectivityNotice")]
    ConnectivityNotice(Option<ConnectivityNoticeModel>),
    #[serde(rename = "connectivityEpisode")]
    ConnectivityEpisode(#[ts(type = "number")] i64),
    #[serde(rename = "jellyfinHealthReceived")]
    JellyfinHealthReceived(JellyfinHealthReceived),
    #[serde(rename = "outageView")]
    OutageView(OutageView),
    #[serde(rename = "veilYieldsToPlayer")]
    VeilYieldsToPlayer(bool),
    #[serde(rename = "jellyfinHealthMachine")]
    JellyfinHealthMachine(Vec<HealthMachineView>),
    #[serde(rename = "jellyfinProbe")]
    JellyfinProbe(ProbeVerdict),
}

pub fn handle(intent: HealthIntent) -> HealthAnswer {
    match intent {
        HealthIntent::ConnectivityCase { reason, fallback } => {
            let kind = connectivity_case_of(reason.as_deref()).or(fallback);
            HealthAnswer::ConnectivityCase(ConnectivityCaseView {
                kind,
                copy: kind.map(connectivity_copy),
            })
        }
        HealthIntent::ConnectivityNotice {
            offline_auto,
            reason,
            episode,
            done_occasion,
        } => HealthAnswer::ConnectivityNotice(connectivity_notice_of(
            offline_auto,
            reason.as_deref(),
            episode,
            done_occasion.as_deref(),
        )),
        HealthIntent::ConnectivityEpisode {
            episode,
            was_offline_auto,
            is_offline_auto,
        } => HealthAnswer::ConnectivityEpisode(next_connectivity_episode(episode, was_offline_auto, is_offline_auto)),
        HealthIntent::JellyfinHealthReceived {
            health,
            state,
            since,
            now,
        } => {
            let next = receive_jellyfin_health(&health, state, since, now);
            HealthAnswer::JellyfinHealthReceived(JellyfinHealthReceived {
                health: next.unwrap_or(health),
                changed: next.is_some(),
            })
        }
        HealthIntent::OutageView {
            health,
            now,
            clock_offset_ms,
        } => HealthAnswer::OutageView(outage_view(&health, now, clock_offset_ms)),
        HealthIntent::VeilYieldsToPlayer {
            player_open,
            reason,
            phase,
        } => HealthAnswer::VeilYieldsToPlayer(veil_yields_to_player(player_open, reason.as_deref(), phase)),
        HealthIntent::JellyfinHealthMachine { start, steps } => {
            let mut machine = HealthMachine::new(start);
            HealthAnswer::JellyfinHealthMachine(
                steps
                    .iter()
                    .map(|step| {
                        let action = machine.apply(step.input, step.now);
                        HealthMachineView {
                            state: machine.state,
                            since: machine.since,
                            action,
                        }
                    })
                    .collect(),
            )
        }
        HealthIntent::JellyfinProbe { status, body } => HealthAnswer::JellyfinProbe(match body {
            Some(body) => classify_probe(status, &body),
            None => classify_auth_probe(status),
        }),
    }
}
