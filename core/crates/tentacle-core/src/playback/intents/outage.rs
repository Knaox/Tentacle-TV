//! Sur la porte : le PORTILLON DE PANNE d'un lecteur, tenu par le cœur —
//! pendant une panne de Jellyfin aucune erreur n'est dite, le flux perdu est
//! rouvert au retour, et le message de la panne ne se redit pas.
//!
//! Un lecteur ouvre SON portillon (`openOutageGate`), lui dit ce qui lui
//! arrive, et le ferme en se démontant. L'image restée arrêtée après le
//! retour est guettée par la minuterie du cœur, qui le dit par l'évènement
//! `outageGateReopen`.
//!
//! La VUE de la panne et l'état de santé de Jellyfin restent sur la porte de
//! la bibliothèque (`library.*`) : chaque geste REÇOIT l'état de Jellyfin lu à
//! l'instant (`state`), et `outageGateHealth` le redit quand il change sans
//! qu'un lecteur n'ait rien à dire.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::recovery::{
    self, OutageNoticeModel, OutageReturnCheck, PlaybackJellyfinHealthState, PlaybackOutageGateStep,
    PlaybackOutagePhase,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackOutageIntent {
    /// Un lecteur se monte : son portillon, neuf. Rend son numéro (`gate`).
    #[serde(rename = "openOutageGate")]
    OpenOutageGate,
    /// Le lecteur se démonte : sa minuterie tombe, son portillon disparaît.
    #[serde(rename = "closeOutageGate")]
    CloseOutageGate { gate: u32 },
    /// L'état de Jellyfin a changé (`server:jellyfin`) : la minuterie d'un
    /// portillon le lira en tombant.
    #[serde(rename = "outageGateHealth")]
    OutageGateHealth { state: PlaybackJellyfinHealthState },
    /// Le lecteur rapporte une erreur : `silenced` pendant la panne, `reopen`
    /// juste après le retour (une fois), sinon `diagnose`.
    #[serde(rename = "outageGateReport")]
    OutageGateReport {
        gate: u32,
        state: PlaybackJellyfinHealthState,
    },
    /// Jellyfin vient de revenir. `started` : une image était affichée ;
    /// `engineChecksStream` : le moteur sait dire s'il a perdu son flux sans
    /// erreur (mpv) — il est alors interrogé (`checkStream`).
    #[serde(rename = "outageGateRecovered", rename_all = "camelCase")]
    OutageGateRecovered {
        gate: u32,
        state: PlaybackJellyfinHealthState,
        started: bool,
        #[serde(default)]
        #[ts(optional = nullable)]
        engine_checks_stream: Option<bool>,
    },
    /// La réponse du moteur au bon d'un retour (`lost` : flux perdu ; une
    /// vérification qui échoue se rend `false`).
    #[serde(rename = "outageGateStreamChecked")]
    OutageGateStreamChecked {
        gate: u32,
        state: PlaybackJellyfinHealthState,
        check: OutageReturnCheck,
        lost: bool,
    },
    /// Le lecteur attend des données (`true`) ou rejoue (`false`).
    #[serde(rename = "outageGateStalled")]
    OutageGateStalled {
        gate: u32,
        state: PlaybackJellyfinHealthState,
        on: bool,
    },
    /// Le message de la panne pour ce lecteur (`phase`, `state`, `recoveries` :
    /// ceux de la vue de la panne) ; `null` : rien à dire, ou déjà dit.
    #[serde(rename = "outageGateNotice")]
    OutageGateNotice {
        gate: u32,
        phase: PlaybackOutagePhase,
        state: PlaybackJellyfinHealthState,
        recoveries: f64,
    },
    /// Le compte à rebours du message est fini, ou il a été chassé : il ne
    /// reparaît qu'à la prochaine occasion.
    #[serde(rename = "outageGateNoticeDone")]
    OutageGateNoticeDone {
        gate: u32,
        #[serde(default)]
        #[ts(optional = nullable)]
        occasion: Option<String>,
    },
}

/// Le portillon qu'un lecteur vient d'ouvrir.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaybackOutageGateHandle {
    pub gate: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackOutageAnswer {
    #[serde(rename = "openOutageGate")]
    OpenOutageGate(PlaybackOutageGateHandle),
    #[serde(rename = "closeOutageGate")]
    CloseOutageGate(()),
    #[serde(rename = "outageGateHealth")]
    OutageGateHealth(()),
    #[serde(rename = "outageGateReport")]
    OutageGateReport(PlaybackOutageGateStep),
    #[serde(rename = "outageGateRecovered")]
    OutageGateRecovered(PlaybackOutageGateStep),
    #[serde(rename = "outageGateStreamChecked")]
    OutageGateStreamChecked(PlaybackOutageGateStep),
    #[serde(rename = "outageGateStalled")]
    OutageGateStalled(PlaybackOutageGateStep),
    #[serde(rename = "outageGateNotice")]
    OutageGateNotice(Option<OutageNoticeModel>),
    #[serde(rename = "outageGateNoticeDone")]
    OutageGateNoticeDone(()),
}

pub fn handle(context: &CoreContext, intent: PlaybackOutageIntent) -> Result<PlaybackOutageAnswer, Refusal> {
    use PlaybackOutageAnswer as A;
    use PlaybackOutageIntent as I;
    Ok(match intent {
        I::OpenOutageGate => A::OpenOutageGate(PlaybackOutageGateHandle {
            gate: recovery::open_outage_gate(context),
        }),
        I::CloseOutageGate { gate } => {
            recovery::close_outage_gate(context, gate);
            A::CloseOutageGate(())
        }
        I::OutageGateHealth { state } => {
            recovery::outage_gate_health(context, state);
            A::OutageGateHealth(())
        }
        I::OutageGateReport { gate, state } => A::OutageGateReport(recovery::outage_gate_report(context, gate, state)?),
        I::OutageGateRecovered {
            gate,
            state,
            started,
            engine_checks_stream,
        } => A::OutageGateRecovered(recovery::outage_gate_recovered(
            context,
            gate,
            state,
            started,
            engine_checks_stream == Some(true),
        )?),
        I::OutageGateStreamChecked {
            gate,
            state,
            check,
            lost,
        } => A::OutageGateStreamChecked(recovery::outage_gate_stream_checked(context, gate, state, check, lost)?),
        I::OutageGateStalled { gate, state, on } => {
            A::OutageGateStalled(recovery::outage_gate_stalled(context, gate, state, on)?)
        }
        I::OutageGateNotice {
            gate,
            phase,
            state,
            recoveries,
        } => A::OutageGateNotice(recovery::outage_gate_notice(context, gate, phase, state, recoveries)?),
        I::OutageGateNoticeDone { gate, occasion } => {
            recovery::outage_gate_notice_done(context, gate, occasion)?;
            A::OutageGateNoticeDone(())
        }
    })
}
