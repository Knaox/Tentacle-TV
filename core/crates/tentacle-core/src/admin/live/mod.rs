//! LES SÉANCES EN COURS, TENUES : l'instantané relu toutes les trois secondes tant qu'une page le suit, et chaque commande menée
//! jusqu'à son effet — demandée, constatée dans l'instantané suivant, ou en retard. L'app dessine ce que dit l'évènement
//! `admin/live` ; elle ne relit rien, ne compte aucun délai.
//!
//! ```text
//! liveFollow ─▶ évènement `live` : la page, l'état de chaque commande
//! liveAct    ─▶ ce qu'il faut en dire tout de suite ; l'arrêt constaté vient par `liveSaid`
//! liveLeave
//! ```

mod held;
mod run;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::sessions_page::{SessionAction, SessionsPage};
use crate::context::CoreContext;
use crate::text::said::Said;

/// Ce qu'accepte un message d'administrateur : son titre, son texte, combien de temps il reste (`null` : jusqu'à ce qu'on le
/// ferme).
pub const HEADER_MAX: u32 = 100;
pub const TEXT_MAX: u32 = 1_000;
pub const STAYS_MS: [Option<u32>; 4] = [None, Some(10_000), Some(30_000), Some(60_000)];

/// Le bouton dont la commande est en route.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum LiveButton {
    Playstate,
    Stop,
    Message,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum LiveStep {
    /// Demandée : on attend l'appareil.
    Asked,
    /// Constatée.
    Done,
    /// L'appareil tarde.
    Late,
}

/// Où en est la commande envoyée à une séance ou à une salle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveLine {
    pub step: LiveStep,
    pub text: Said,
}

/// Où en est une lecture : à dessiner seconde après seconde entre deux instantanés.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LivePlace {
    /// La position, à l'instant `at_ms` de l'horloge de CET appareil. Elle avance d'une seconde par seconde, sauf en pause.
    pub seconds: f64,
    pub at_ms: f64,
    pub duration_seconds: Option<f64>,
    pub paused: bool,
}

/// Une séance ou une salle : ce que la page ne dit pas déjà.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveTarget {
    pub id: String,
    pub place: Option<LivePlace>,
    /// Pourquoi le serveur convertit, en mots d'administrateur.
    pub reasons: Vec<Said>,
    pub busy: Option<LiveButton>,
    pub line: Option<LiveLine>,
}

/// Les bornes d'un message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LiveMessageLimits {
    pub header_max: u32,
    pub text_max: u32,
    pub stays_ms: Vec<Option<u32>>,
}

/// Ce que l'écran montre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveView {
    /// `null` : rien n'est encore venu.
    pub page: Option<Box<SessionsPage>>,
    /// Le premier instantané a été refusé : on le redemande tout de même.
    pub refused: bool,
    pub targets: Vec<LiveTarget>,
    pub limits: LiveMessageLimits,
}

/// Ce qu'un geste a donné.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveOutcome {
    /// Parti. Sinon, une feuille garde ce qu'on y a écrit.
    pub sent: bool,
    /// À dire ; `null` : rien, l'écran le montre.
    pub said: Option<Said>,
    /// Une bonne nouvelle, ou un échec.
    pub good: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AdminLiveIntent {
    /// La page est devant : l'instantané part, puis se relit. Redemandé, il repart aussitôt.
    LiveFollow { locale: String },
    /// Elle ne l'est plus : plus une demande.
    LiveLeave,
    /// Pause, reprise, arrêt, message : mené jusqu'à son effet.
    LiveAct { action: SessionAction },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AdminLiveAnswer {
    LiveFollow(()),
    LiveLeave(()),
    LiveAct(LiveOutcome),
}

/// Ce que l'administration dit d'elle-même.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum AdminEvent {
    /// L'instantané, ou l'état d'une commande, a changé.
    Live { view: Box<LiveView> },
    /// Un arrêt vient d'être constaté : à dire une fois.
    LiveSaid { said: Said },
}

pub async fn handle(context: &CoreContext, intent: AdminLiveIntent) -> AdminLiveAnswer {
    match intent {
        AdminLiveIntent::LiveFollow { locale } => {
            run::follow(context, locale);
            AdminLiveAnswer::LiveFollow(())
        }
        AdminLiveIntent::LiveLeave => {
            run::leave(context);
            AdminLiveAnswer::LiveLeave(())
        }
        AdminLiveIntent::LiveAct { action } => AdminLiveAnswer::LiveAct(run::act(context, &action).await),
    }
}
