//! Ce que fait le lecteur quand l'application change de PRÉSENCE — Apple TV,
//! Android TV (et toute cible qui sait dire « regardée / masquée / quittée »).
//!
//! Portage à l'identique de `playback/appPresence.ts` (tv-core).
//! - `inactive` : l'app est encore à l'écran mais ne reçoit plus la
//!   télécommande — centre de contrôle, Siri, sélecteur d'apps. On met en
//!   PAUSE et on remonte la POSITION, sans clore la session : la refermer
//!   coupait le transcodage et faisait disparaître la lecture du tableau de
//!   bord pour un simple coup d'œil. Tuée depuis le sélecteur, l'app ne passe
//!   jamais par `background` — la position est déjà partie.
//! - `background` : l'app est quittée et sera suspendue dans les secondes qui
//!   suivent. On ARRÊTE la session, à la position finale.
//! - retour à `active` : le focus va à Lecture — l'app a mis en pause
//!   d'elle-même, un OK doit reprendre. Après une vraie absence, la session
//!   est rouverte et le flux local contrôlé : une suspension peut avoir tué
//!   son serveur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum AppPresence {
    Active,
    Inactive,
    Background,
}

/// Ce qui part vers le serveur : rien, la position (session gardée), l'arrêt
/// (session close), ou la réouverture de la session au retour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum PresenceReport {
    None,
    Position,
    Stop,
    Reopen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PresenceStep {
    /// Mettre la lecture en pause.
    pub pause: bool,
    pub report: PresenceReport,
    /// Rendre le focus au bouton Lecture.
    pub focus_play: bool,
    /// Vérifier que le flux répond encore (et le relancer sinon).
    pub check_stream: bool,
}

const fn step(pause: bool, report: PresenceReport, focus_play: bool, check_stream: bool) -> PresenceStep {
    PresenceStep {
        pause,
        report,
        focus_play,
        check_stream,
    }
}

const NOTHING: PresenceStep = step(false, PresenceReport::None, false, false);

/// Une valeur d'`AppState` inconnue (`unknown`, `extension`) ne compte pas.
pub fn presence_of(state: &str) -> Option<AppPresence> {
    match state {
        "active" => Some(AppPresence::Active),
        "inactive" => Some(AppPresence::Inactive),
        "background" => Some(AppPresence::Background),
        _ => None,
    }
}

pub fn presence_step(from: AppPresence, to: AppPresence) -> PresenceStep {
    if from == to {
        return NOTHING;
    }
    match to {
        // Seulement depuis l'écran : un retour passe directement de `background` à `active`.
        AppPresence::Inactive if from == AppPresence::Active => step(true, PresenceReport::Position, false, false),
        AppPresence::Inactive => NOTHING,
        AppPresence::Background => step(true, PresenceReport::Stop, false, false),
        // Retour à l'écran.
        AppPresence::Active if from == AppPresence::Background => step(false, PresenceReport::Reopen, true, true),
        AppPresence::Active => step(false, PresenceReport::None, true, false),
    }
}
