//! L'ACCÈS d'un compte à Tentacle — le CONTRAT entre le serveur et les
//! clients. Pendant de `accountAccessContract.ts` (shared, recopié dans le
//! backend). Jellyfin fait foi : `IsDisabled` et `AccessSchedules` de la
//! politique du compte.
//!
//! ⚠️ Ces noms traversent le réseau : ils ne se renomment jamais.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::family::parental::AccessScheduleDto;

/// La route lue par les clients : l'état du compte de la session.
pub const ACCOUNT_ACCESS_ROUTE: &str = "/api/account/access";
/// Le code d'erreur d'une porte qui refuse un compte bloqué.
pub const ACCOUNT_ACCESS_ERROR: &str = "account_access";
/// La raison d'un `auth_error` du socket pour un compte bloqué.
pub const ACCOUNT_ACCESS_AUTH_ERROR: &str = "account_access";
/// Le code de fermeture du socket d'un compte qui vient d'être bloqué.
pub const ACCOUNT_ACCESS_CLOSE_CODE: u16 = 4012;
/// Pourquoi une NOUVELLE connexion est refusée. Liste FERMÉE.
pub const ACCOUNT_CONNECT_REFUSALS: [&str; 4] = [
    "account_disabled",
    "account_locked_out",
    "account_outside_schedule",
    "account_max_sessions",
];
/// Statut HTTP d'une connexion refusée pour une de ces raisons.
pub const ACCOUNT_CONNECT_REFUSAL_STATUS: u16 = 403;

/// L'état d'accès d'un compte.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(tag = "state", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AccountAccessState {
    /// Le compte peut se servir de Tentacle.
    Allowed,
    /// Le compte est désactivé dans Jellyfin.
    Disabled {
        /// Vrai : désactivé après trop de mots de passe faux. Absent : non.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        locked_out: Option<bool>,
    },
    /// Le compte est hors de ses plages horaires.
    OutsideSchedule {
        /// Les plages PERMISES, en heures LOCALES du serveur. Vide : inconnues.
        schedules: Vec<AccessScheduleDto>,
        /// La prochaine ouverture (ms) ; rien : jamais, ou inconnue.
        #[ts(type = "number | null")]
        next_opening: Option<f64>,
    },
}

/// Vrai si `value` est un état d'accès BLOQUÉ bien formé (lu sur le réseau).
pub fn is_blocked_account_access(value: &Value) -> bool {
    // `typeof [] === "object"` : une liste n'a pas d'état.
    match value.get("state").and_then(Value::as_str) {
        Some("disabled") => value.get("lockedOut").is_none_or(Value::is_boolean),
        Some("outsideSchedule") => {
            value.get("schedules").is_some_and(Value::is_array)
                && value
                    .get("nextOpening")
                    .is_some_and(|next| next.is_null() || next.is_number())
        }
        _ => false,
    }
}

/// L'état bloqué que porte un corps de refus `{ error: "account_access", … }` ;
/// le corps sans son champ `error`, tel qu'il est venu. Sinon rien.
pub fn account_access_refusal_of(body: &Value) -> Option<Value> {
    let fields = body.as_object()?;
    if fields.get("error").and_then(Value::as_str) != Some(ACCOUNT_ACCESS_ERROR) {
        return None;
    }
    let mut rest = fields.clone();
    rest.remove("error");
    let rest = Value::Object(rest);
    is_blocked_account_access(&rest).then_some(rest)
}

/// Le corps d'une connexion refusée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountConnectRefusalBody {
    pub message: String,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub code: crate::wire::FixedStr,
    /// `account_max_sessions` : le maximum fixé par l'administrateur.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub max_sessions: Option<f64>,
}

/// La raison d'une connexion refusée que porte un corps de réponse — sinon rien.
pub fn account_connect_refusal_of(body: &Value) -> Option<AccountConnectRefusalBody> {
    let code = body.get("code").and_then(Value::as_str)?;
    let code = ACCOUNT_CONNECT_REFUSALS.into_iter().find(|known| *known == code)?;
    Some(AccountConnectRefusalBody {
        message: body
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        code,
        max_sessions: body.get("maxSessions").and_then(Value::as_f64),
    })
}
