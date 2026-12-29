//! « JUMELER UNE TV » SANS SERVEUR TENTACLE — approuver, depuis le compte
//! ouvert, le code Quick Connect qu'affiche une TV (ou tout appareil qui se
//! connecte à Jellyfin). `POST /QuickConnect/Authorize?code=…` au nom de la
//! session : Jellyfin remet alors à la TV un jeton DE CE COMPTE. Aucun secret
//! ne passe par ici (la TV garde le sien), aucun jeton n'en sort.
//!
//! Avec un serveur Tentacle, une TV se jumelle par le serveur (son code à
//! quatre caractères) : ce geste ne sert qu'en direct.
//!
//! Quick Connect coupé, Jellyfin répond à `Authorize` par un 401 — qui se lirait
//! comme une session finie : `GET /QuickConnect/Enabled` est donc lu d'abord.
//! Mesuré (Jellyfin 10.11.11, banc du 13/11) : un code inconnu → 404 ; un code
//! déjà approuvé → 500 (« Request is already authorized ») — dit tel quel.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::direct::REFUSAL_DIRECT_ONLY;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::freshness::stale;
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::session::SessionMode;

/// Les chiffres d'un code Quick Connect de Jellyfin.
pub const QUICK_CONNECT_CODE_LENGTH: usize = 6;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ApproveCodeIntent {
    /// Le code affiché par l'appareil (les espaces sont ignorés).
    ApproveCode { code: String },
    /// Avec un serveur : le code de quatre caractères de la TV (`pair_server`).
    PairTv { code: String },
    /// Avec un serveur : l'adresse qu'une TV joindrait ; rien : le jumelage est impossible.
    PairingAddress,
    /// Un ADMINISTRATEUR : tous les appareils jumelés du serveur (`pair_admin`).
    AllDevices,
    /// Un ADMINISTRATEUR révoque un appareil ; la liste relue.
    RevokeAnyDevice { id: String },
    /// Le code de provisionnement.
    Provisioning,
    /// L'activer (date d'expiration ISO exigée) ou le couper ; le compte dédié si identifiant ET
    /// mot de passe sont donnés.
    SetProvisioning {
        enabled: bool,
        expires_at: Option<String>,
        username: Option<String>,
        password: Option<String>,
    },
    /// Un code neuf, désactivé.
    RegenerateProvisioning,
}

/// Ce qu'est devenu le code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ApproveOutcome {
    /// Approuvé : l'appareil se connecte à sa prochaine relecture (cinq secondes au plus).
    Approved,
    /// Six chiffres attendus.
    BadCode,
    /// Aucun appareil n'attend ce code (faux, ou expiré : un code vit dix minutes).
    UnknownCode,
    /// Ce code est déjà approuvé : l'appareil se connecte déjà.
    AlreadyApproved,
    /// Quick Connect est coupé sur ce Jellyfin (Tableau de bord › Général).
    Disabled,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum ApproveCodeAnswer {
    ApproveCode(ApproveOutcome),
    PairTv(super::pair_server::PairTvOutcome),
    PairingAddress(Option<String>),
    AllDevices(Vec<super::pair_admin::AdminPairedDevice>),
    /// La liste relue.
    RevokeAnyDevice(Vec<super::pair_admin::AdminPairedDevice>),
    Provisioning(super::pair_admin::ProvisioningOutcome),
    SetProvisioning(super::pair_admin::ProvisioningOutcome),
    RegenerateProvisioning(super::pair_admin::ProvisioningOutcome),
}

/// La porte du jumelage : approuver (direct), jumeler (serveur), et la part de l'administrateur.
pub async fn handle_approve(context: &CoreContext, intent: ApproveCodeIntent) -> Result<ApproveCodeAnswer, Refusal> {
    use super::{pair_admin, pair_server};
    Ok(match intent {
        ApproveCodeIntent::ApproveCode { code } => {
            let outcome = approve_code(context, &code).await?;
            if matches!(outcome, ApproveOutcome::Approved) {
                stale::newcomer(context);
            }
            ApproveCodeAnswer::ApproveCode(outcome)
        }
        ApproveCodeIntent::PairTv { code } => {
            let outcome = pair_server::pair_tv(context, &code).await?;
            if matches!(outcome, pair_server::PairTvOutcome::Paired) {
                stale::newcomer(context);
            }
            ApproveCodeAnswer::PairTv(outcome)
        }
        ApproveCodeIntent::PairingAddress => {
            ApproveCodeAnswer::PairingAddress(pair_server::pairing_address(context).await?)
        }
        ApproveCodeIntent::AllDevices => ApproveCodeAnswer::AllDevices(pair_admin::all_devices(context).await?),
        ApproveCodeIntent::RevokeAnyDevice { id } => {
            ApproveCodeAnswer::RevokeAnyDevice(pair_admin::revoke_any_device(context, &id).await?)
        }
        ApproveCodeIntent::Provisioning => ApproveCodeAnswer::Provisioning(pair_admin::provisioning(context).await?),
        ApproveCodeIntent::SetProvisioning {
            enabled,
            expires_at,
            username,
            password,
        } => {
            let body =
                pair_admin::provisioning_body(enabled, expires_at.as_deref(), username.as_deref(), password.as_deref());
            ApproveCodeAnswer::SetProvisioning(pair_admin::set_provisioning(context, body).await?)
        }
        ApproveCodeIntent::RegenerateProvisioning => {
            ApproveCodeAnswer::RegenerateProvisioning(pair_admin::regenerate_provisioning(context).await?)
        }
    })
}

/// Le code tel que Jellyfin l'attend, ou rien s'il n'en a pas la forme.
fn normalized(code: &str) -> Option<String> {
    let code: String = code.chars().filter(|character| !character.is_whitespace()).collect();
    (code.len() == QUICK_CONNECT_CODE_LENGTH && code.chars().all(|character| character.is_ascii_digit()))
        .then_some(code)
}

/// `accounts/approveCode`.
pub async fn approve_code(context: &CoreContext, code: &str) -> Result<ApproveOutcome, Refusal> {
    let Some(code) = normalized(code) else {
        return Ok(ApproveOutcome::BadCode);
    };
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    if session.mode != SessionMode::Direct {
        return Err(Refusal(REFUSAL_DIRECT_ONLY));
    }
    let client = context.jellyfin().map_err(|error| Refusal(error.code()))?;
    if matches!(client.get::<bool>("/QuickConnect/Enabled", &[]).await, Ok(false)) {
        return Ok(ApproveOutcome::Disabled);
    }
    let request = JellyfinRequest::post("/QuickConnect/Authorize").query("code", code);
    match client.fetch::<bool>(request).await {
        Ok(true) => Ok(ApproveOutcome::Approved),
        Ok(false) | Err(JellyfinError::NotFound) => Ok(ApproveOutcome::UnknownCode),
        Err(JellyfinError::Status(500)) => Ok(ApproveOutcome::AlreadyApproved),
        Err(JellyfinError::Forbidden) => Ok(ApproveOutcome::Disabled),
        Err(error) => Err(Refusal(error.code())),
    }
}

#[cfg(test)]
#[path = "approve_code_tests.rs"]
mod tests;
