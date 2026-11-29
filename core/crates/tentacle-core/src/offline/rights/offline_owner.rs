//! À QUI appartient le hors ligne d'un appareil — règle de Damien (21/10),
//! commune au mobile et au bureau : au COMPTE AVEC LEQUEL L'APPAREIL S'EST
//! CONNECTÉ, jamais au propriétaire de la Famille, jamais au profil ouvert
//! par « Qui regarde ? ».
//!
//! Portage à l'identique de `rights/offlineOwner.ts` (offline-core) :
//! - seul ce compte garde des titres, les voit et les lit hors connexion ;
//!   dans une session de PROFIL, le hors ligne n'existe pas ;
//! - ses droits s'appliquent toujours (`keepOffline`) : un compte à qui le
//!   serveur le refuse ne voit rien (les fichiers restent, le droit revenu
//!   tout reparaît) ;
//! - plus de connexion pendant un profil → l'appareil revient au compte
//!   (aucun code PIN ne se vérifie sans serveur).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::session_store::{
    OfflineProfileMarkerState, OfflineSessionStorage, account_token_in, account_user_id_in, profile_marker_state_in,
};
use crate::offline::rules::connectivity::OfflineConnectivityState;

/// L'identité qui possède le hors ligne : le compte de l'appareil, même pendant un profil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineOwner {
    pub user_id: String,
    /// Son jeton ; `null` quand le serveur le tient en réserve (le navigateur, pendant un profil).
    pub token: Option<String>,
}

/// Le propriétaire du hors ligne d'après le stockage de session ; `None` sans compte connecté.
pub fn offline_owner_of(storage: &OfflineSessionStorage) -> Option<OfflineOwner> {
    let user_id = account_user_id_in(storage)?;
    Some(OfflineOwner {
        user_id,
        token: account_token_in(storage),
    })
}

/// Une session de profil (un autre membre, un invité) est-elle ouverte sur l'appareil ?
pub fn is_profile_session_in(storage: &OfflineSessionStorage) -> bool {
    profile_marker_state_in(storage) == OfflineProfileMarkerState::Active
}

/// Ce que l'on sait du droit `keepOffline` du compte :
/// - `granted` / `refused` : le serveur l'a dit (ou la dernière fois — hors ligne, le dernier mot fait foi) ;
/// - `legacy` : serveur d'avant `account.abilities` — le comportement d'avant ;
/// - `unknown` : jamais su (premier lancement hors ligne) — rien de nouveau, le contenu déjà là reste lisible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineKeepRight {
    Granted,
    Refused,
    Legacy,
    Unknown,
}

/// Les droits du compte, réduits à ce que le hors ligne lit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeepAbilities {
    pub keep_offline: bool,
}

/// La forme de `AccountAbilitiesState` (api-client), lue sans en dépendre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineKeepAbilitiesState {
    Legacy,
    Pending,
    Known { abilities: OfflineKeepAbilities },
}

/// Le droit, d'après ce que le serveur dit maintenant, sinon le dernier mot retenu sur l'appareil.
pub fn keep_right_of(state: &OfflineKeepAbilitiesState, last_known: Option<bool>) -> OfflineKeepRight {
    match (state, last_known) {
        (OfflineKeepAbilitiesState::Legacy, _) => OfflineKeepRight::Legacy,
        (OfflineKeepAbilitiesState::Known { abilities }, _) if abilities.keep_offline => OfflineKeepRight::Granted,
        (OfflineKeepAbilitiesState::Known { .. }, _) => OfflineKeepRight::Refused,
        (OfflineKeepAbilitiesState::Pending, None) => OfflineKeepRight::Unknown,
        (OfflineKeepAbilitiesState::Pending, Some(true)) => OfflineKeepRight::Granted,
        (OfflineKeepAbilitiesState::Pending, Some(false)) => OfflineKeepRight::Refused,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSurfaceInput {
    /// Une session de profil est ouverte.
    pub profile_session: bool,
    pub keep_right: OfflineKeepRight,
    /// Le client et son serveur savent garder un titre (capacités du transfert).
    pub engine_can_keep: bool,
    /// Le compte a au moins un titre gardé sur l'appareil.
    pub has_content: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSurface {
    /// Montrer QUOI QUE CE SOIT du hors ligne : page, rangées, marqueurs, réglages, suivi.
    pub visible: bool,
    /// Proposer « Garder hors ligne ».
    pub can_keep: bool,
}

const NOTHING: OfflineSurface = OfflineSurface {
    visible: false,
    can_keep: false,
};

/// Ce que l'interface montre du hors ligne.
pub fn offline_surface_of(input: &OfflineSurfaceInput) -> OfflineSurface {
    if input.profile_session || input.keep_right == OfflineKeepRight::Refused {
        return NOTHING;
    }
    if input.keep_right == OfflineKeepRight::Unknown {
        return OfflineSurface {
            visible: input.has_content,
            can_keep: false,
        };
    }
    let can_keep = input.engine_can_keep;
    OfflineSurface {
        visible: can_keep || input.has_content,
        can_keep,
    }
}

/// Ce qu'une session de profil devient selon la connectivité :
/// - `none` : rien à faire (session du compte, ou en ligne) ;
/// - `returnToAccount` : plus de connexion → l'appareil revient au compte ;
/// - `cancelManual` : le hors ligne MANUEL est un choix du compte, il
///   n'existe pas pour un profil ;
/// - `stranded` : plus de connexion, mais le compte ne peut pas revenir sans
///   le serveur (le navigateur, dont le serveur tient le jeton) — l'attente.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineSessionFallback {
    None,
    ReturnToAccount,
    CancelManual,
    Stranded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSessionFallbackInput {
    pub profile_session: bool,
    pub connectivity: OfflineConnectivityState,
    /// Le jeton du compte est sur l'appareil (bureau, mobile) : il peut revenir sans le serveur.
    pub account_restorable: bool,
}

pub fn offline_session_fallback(input: &OfflineSessionFallbackInput) -> OfflineSessionFallback {
    if !input.profile_session {
        return OfflineSessionFallback::None;
    }
    match input.connectivity {
        OfflineConnectivityState::OfflineManual => OfflineSessionFallback::CancelManual,
        OfflineConnectivityState::OfflineAuto if input.account_restorable => OfflineSessionFallback::ReturnToAccount,
        OfflineConnectivityState::OfflineAuto => OfflineSessionFallback::Stranded,
        OfflineConnectivityState::Checking | OfflineConnectivityState::Online => OfflineSessionFallback::None,
    }
}
