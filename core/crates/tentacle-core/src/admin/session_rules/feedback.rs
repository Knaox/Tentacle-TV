//! Le RETOUR d'une commande envoyée à une session ou à une salle
//! (`commandFeedback.ts`) : envoyée, acceptée, constatée dans l'instantané
//! suivant (ou en retard, ou refusée), puis effacée. Pur, horloge en entrée.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const LATE_AFTER_MS: f64 = 9_000.0;
pub const LATE_VISIBLE_MS: f64 = 15_000.0;
pub const VERDICT_VISIBLE_MS: f64 = 2_400.0;
pub const SENDING_TIMEOUT_MS: f64 = 20_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminCommandKind")]
pub enum CommandKind {
    Pause,
    Unpause,
    Stop,
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminFeedbackPhase")]
pub enum FeedbackPhase {
    Sending,
    Waiting,
    Late,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminFeedback")]
pub struct Feedback {
    pub command: CommandKind,
    pub phase: FeedbackPhase,
    /// Début de la phase courante (ms).
    pub at: f64,
}

/// Ce que l'instantané dit d'une cible : quelque chose y est lu, en pause ou non.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminTargetState")]
pub struct TargetState {
    pub playing: bool,
    pub is_paused: bool,
}

/// L'état d'un bouton d'après le retour de sa commande.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminButtonStatus")]
pub enum ButtonStatus {
    Idle,
    Busy,
    Done,
    Error,
}

pub fn is_applied(command: CommandKind, target: Option<TargetState>) -> bool {
    match command {
        CommandKind::Pause => target.is_some_and(|t| t.playing && t.is_paused),
        CommandKind::Unpause => target.is_some_and(|t| t.playing && !t.is_paused),
        CommandKind::Stop => target.is_none_or(|t| !t.playing),
        // Aucun appareil n'accuse réception d'un message : l'acceptation suffit.
        CommandKind::Message => true,
    }
}

impl Feedback {
    pub fn sending(command: CommandKind, now: f64) -> Self {
        Self {
            command,
            phase: FeedbackPhase::Sending,
            at: now,
        }
    }

    pub fn accepted(self, now: f64) -> Self {
        let phase = if self.command == CommandKind::Message {
            FeedbackPhase::Done
        } else {
            FeedbackPhase::Waiting
        };
        Self { phase, at: now, ..self }
    }

    pub fn failed(self, now: f64) -> Self {
        Self {
            phase: FeedbackPhase::Failed,
            at: now,
            ..self
        }
    }

    /// La phase suivante d'après l'instantané ; `None` : le retour s'efface.
    pub fn settle(self, target: Option<TargetState>, now: f64) -> Option<Self> {
        let elapsed = now - self.at;
        let to = |phase| Some(Self { phase, at: now, ..self });
        match self.phase {
            FeedbackPhase::Sending if elapsed >= SENDING_TIMEOUT_MS => to(FeedbackPhase::Failed),
            FeedbackPhase::Sending => Some(self),
            FeedbackPhase::Waiting | FeedbackPhase::Late if is_applied(self.command, target) => to(FeedbackPhase::Done),
            FeedbackPhase::Waiting if elapsed >= LATE_AFTER_MS => to(FeedbackPhase::Late),
            FeedbackPhase::Waiting => Some(self),
            FeedbackPhase::Late if elapsed >= LATE_VISIBLE_MS => None,
            FeedbackPhase::Late => Some(self),
            FeedbackPhase::Done | FeedbackPhase::Failed if elapsed >= VERDICT_VISIBLE_MS => None,
            FeedbackPhase::Done | FeedbackPhase::Failed => Some(self),
        }
    }

    /// Vient-on de constater l'effet (pour l'annoncer) ?
    pub fn confirmed_by(self, next: Option<Self>) -> bool {
        next.is_some_and(|n| n.phase == FeedbackPhase::Done)
            && self.phase != FeedbackPhase::Done
            && self.command != CommandKind::Message
    }
}

/// L'état d'un bouton qui porte `commands`.
pub fn button_status(feedback: Option<Feedback>, commands: &[CommandKind]) -> ButtonStatus {
    let Some(feedback) = feedback.filter(|f| commands.contains(&f.command)) else {
        return ButtonStatus::Idle;
    };
    match feedback.phase {
        FeedbackPhase::Sending | FeedbackPhase::Waiting => ButtonStatus::Busy,
        FeedbackPhase::Failed => ButtonStatus::Error,
        // Le message n'a pas d'autre témoin que son bouton ; une pause se voit dans la ligne d'état.
        FeedbackPhase::Done if feedback.command == CommandKind::Message => ButtonStatus::Done,
        FeedbackPhase::Done | FeedbackPhase::Late => ButtonStatus::Idle,
    }
}
