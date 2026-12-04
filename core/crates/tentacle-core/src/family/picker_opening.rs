//! « Qui regarde ? » À L'OUVERTURE d'une session, pour les écrans sans TypeScript : pour QUELLE
//! session la question se pose, où lire la réponse, et ce que vaut la réponse fraîche du serveur
//! quand l'app s'est ouverte sur la foi du miroir (`gateMachine.ts`, mode `late`).
//!
//! K-17 (4 déc. 2026, mots de Damien) : « À la prochaine connexion les membres verront la page de
//! sélection de profil » — une famille que l'administrateur vient de créer pour un compte doit se
//! voir dès l'ouverture SUIVANTE, sans que le compte ait rien accepté. Deux trous d'avant :
//! - une connexion par mot de passe ne posait jamais la question (seul un lancement le faisait) ;
//! - le miroir (la dernière réponse gardée) datait d'AVANT la famille : l'app s'ouvrait sans la
//!   question, qui ne venait qu'au lancement d'après.
//!
//! Module pur : `picker_opening_tests.rs`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// L'attente bornée (`LAUNCH_CHECK_BUDGET_MS`) : l'app ouverte d'après le miroir, la réponse du
/// serveur peut encore imposer « Qui regarde ? » pendant ce délai ; plus tardive, elle ne vaudra
/// qu'à l'ouverture suivante (une page en cours d'usage ne se couvre pas).
pub const LAUNCH_CHECK_BUDGET_MS: i64 = 1500;

/// D'où vient la session que l'app vient de poser.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SessionOrigin {
    /// Relue du lancement précédent.
    Restored,
    /// Ouverte ici par une connexion (mot de passe, connexion rapide, inscription).
    SignedIn,
    /// Ouverte ici par le choix d'un profil (« Qui regarde ? », « Changer de profil »).
    ProfilePicked,
}

/// Où l'écran lit la réponse à la question de l'ouverture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OpeningQuestion {
    /// La question ne se pose pas pour cette session.
    None,
    /// Le miroir d'abord (décider sans attendre), le serveur en fond.
    MirrorFirst,
    /// Le serveur seul : on vient de s'y connecter, le miroir date d'une session d'avant.
    ServerOnly,
}

/// La question de l'ouverture pour une session posée. `with_server` : un serveur Tentacle (en
/// connexion directe, ce sont les comptes de l'appareil : s'y connecter, c'est déjà choisir).
pub fn opening_question(origin: SessionOrigin, with_server: bool) -> OpeningQuestion {
    match origin {
        SessionOrigin::Restored => OpeningQuestion::MirrorFirst,
        SessionOrigin::SignedIn if with_server => OpeningQuestion::ServerOnly,
        SessionOrigin::SignedIn | SessionOrigin::ProfilePicked => OpeningQuestion::None,
    }
}

/// L'app s'est ouverte d'après le miroir, `elapsed_ms` plus tôt : la réponse fraîche du serveur
/// impose-t-elle encore « Qui regarde ? » ? Dans l'attente bornée seulement, et jamais une fois
/// qu'un profil a été choisi dans ce lancement (`settled` : la question a déjà sa réponse).
pub fn late_answer_asks(fresh_asks: bool, elapsed_ms: i64, settled: bool) -> bool {
    fresh_asks && !settled && (0..=LAUNCH_CHECK_BUDGET_MS).contains(&elapsed_ms)
}
