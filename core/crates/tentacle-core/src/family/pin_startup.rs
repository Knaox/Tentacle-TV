//! La PROPOSITION du code PIN à la connexion (« Action recommandée : posez votre code PIN ») —
//! QUAND elle paraît, quand elle se tait, et ce que fait chaque réponse. Pendant de
//! `FamilyPinStartup.tsx` (web) et `FamilyPinStartupHost.tsx` (mobile), pour les écrans sans
//! TypeScript. QUI la voit : `pin_reminder` (le propriétaire ou un membre sans code, en session
//! personnelle, rappel `familyPin` connu du serveur et pas masqué par le compte).
//!
//! K-18 (4 déc. 2026, mots de Damien) : « une proposition pour y mettre un code PIN apparaîtra à la
//! connexion, avec possibilité de ne plus afficher ». Trois réponses, dites telles quelles :
//! - « Poser un code PIN » : la fenêtre du code, à SA place (jamais deux l'une sur l'autre) ;
//! - « Plus tard » (ou fermée sans répondre) : tue pour CE lancement, elle revient à la
//!   connexion suivante ;
//! - « Ne plus afficher » : le rappel est masqué pour le COMPTE (`familyPin`) — plus jamais, sur
//!   aucun appareil ; la carte de Réglages › Famille reste.
//!
//! Module pur : `pin_startup_tests.rs`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::pin_reminder::FamilyPinReminder;

/// Le calme exigé avant de paraître (`SETTLE_MS`) : l'app s'installe, le rideau d'un profil se lève.
pub const PIN_STARTUP_SETTLE_MS: u64 = 1500;

/// Ce que l'hôte de la fenêtre constate à cet instant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinStartupScene {
    /// Une session est ouverte.
    pub signed_in: bool,
    /// La proposition a déjà tranché pour CETTE session de compte (une fois par connexion).
    pub settled: bool,
    /// L'appareil est hors ligne : la Famille ne se lit pas.
    pub offline: bool,
    /// Un écran d'entrée ou le lecteur : connexion, « Qui regarde ? », jumelage, lecture.
    pub entry_screen: bool,
    /// Autre chose couvre l'app : une fenêtre ouverte, le rideau d'un profil, ou « Qui
    /// regarde ? » qui peut encore s'imposer (l'attente bornée de l'ouverture).
    pub covered: bool,
}

/// Ce que l'hôte fait maintenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PinStartupStep {
    /// Rien, pour cette session : pas de session, ou déjà tranchée.
    Done,
    /// Pas maintenant : la question se repose au prochain changement (route, session, fenêtre).
    Wait,
    /// Lire la Famille et les rappels du compte (`pinProposal`), puis trancher.
    Read,
}

pub fn pin_startup_step(scene: &PinStartupScene) -> PinStartupStep {
    if !scene.signed_in || scene.settled {
        return PinStartupStep::Done;
    }
    if scene.offline || scene.entry_screen || scene.covered {
        return PinStartupStep::Wait;
    }
    PinStartupStep::Read
}

/// La lecture a répondu : la fenêtre paraît-elle ? `None` : la lecture a échoué (serveur muet,
/// serveur sans Famille) — rien pour cette connexion, jamais une fenêtre sur un doute.
pub fn pin_startup_proposes(read: Option<&FamilyPinReminder>) -> bool {
    read.is_some_and(|reminder| reminder.startup)
}

/// Les réponses de la fenêtre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PinStartupChoice {
    /// « Poser un code PIN ».
    Set,
    /// « Plus tard », Échap, un clic à côté.
    Later,
    /// « Ne plus afficher ».
    Never,
}

/// Ce qu'une réponse fait faire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinStartupEffect {
    /// Ouvrir la fenêtre du code à la place de la proposition.
    pub open_pin_editor: bool,
    /// Masquer le rappel pour le COMPTE (`pinProposalDismiss`).
    pub dismiss_for_account: bool,
}

pub fn pin_startup_effect(choice: PinStartupChoice) -> PinStartupEffect {
    PinStartupEffect {
        open_pin_editor: choice == PinStartupChoice::Set,
        dismiss_for_account: choice == PinStartupChoice::Never,
    }
}
