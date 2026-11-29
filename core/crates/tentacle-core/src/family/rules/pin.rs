//! Le code PIN : sa forme, ses essais ratés et ses blocages.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::family::limits::{FAMILY_PIN_LENGTH, FAMILY_PIN_LOCK_STEPS_MS, FAMILY_PIN_MAX_FAILURES};

/// Exactement quatre chiffres ASCII (`/^[0-9]{4}$/`).
pub fn is_valid_pin_text(value: &str) -> bool {
    value.len() == FAMILY_PIN_LENGTH && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// `isValidPin` : un TEXTE de quatre chiffres ; toute autre valeur est refusée.
pub fn is_valid_pin(value: &Value) -> bool {
    value.as_str().is_some_and(is_valid_pin_text)
}

/// Les essais ratés d'un profil. `locked_until` en millisecondes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinAttemptState {
    #[ts(type = "number")]
    pub failures: i64,
    #[ts(type = "number")]
    pub lock_count: i64,
    #[ts(type = "number | null")]
    pub locked_until: Option<i64>,
}

/// Peut-on essayer un PIN maintenant ? Bloqué (`until`), ou libre (`attemptsLeft`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinGate {
    pub locked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub until: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub attempts_left: Option<i64>,
}

pub fn pin_gate(state: Option<&PinAttemptState>, now: i64) -> PinGate {
    let locked_until = state.and_then(|state| state.locked_until);
    if let Some(until) = locked_until.filter(|until| *until > now) {
        return PinGate {
            locked: true,
            until: Some(until),
            attempts_left: None,
        };
    }
    // Un blocage échu repart de zéro essai.
    let failures = if locked_until.is_some() {
        0
    } else {
        state.map_or(0, |state| state.failures)
    };
    PinGate {
        locked: false,
        until: None,
        attempts_left: Some((FAMILY_PIN_MAX_FAILURES - failures).max(0)),
    }
}

/// La durée du blocage n° `lock_count` (le premier vaut 0) : croissante, le
/// dernier pas se répète.
pub fn pin_lock_duration(lock_count: i64) -> i64 {
    let last = FAMILY_PIN_LOCK_STEPS_MS.len() - 1;
    let index = usize::try_from(lock_count.max(0)).map_or(last, |index| index.min(last));
    FAMILY_PIN_LOCK_STEPS_MS[index]
}

/// Ce que donne un essai raté : l'état suivant, et le blocage qu'il déclenche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinFailureOutcome {
    pub state: PinAttemptState,
    #[ts(type = "number | null")]
    pub locked_until: Option<i64>,
    #[ts(type = "number")]
    pub attempts_left: i64,
}

/// Un essai raté. Un blocage échu repart de zéro essai, mais garde son rang
/// (le suivant dure plus).
pub fn after_pin_failure(state: Option<&PinAttemptState>, now: i64) -> PinFailureOutcome {
    let expired_lock = state
        .and_then(|state| state.locked_until)
        .is_some_and(|until| until <= now);
    let failures = if expired_lock {
        0
    } else {
        state.map_or(0, |state| state.failures)
    } + 1;
    let lock_count = state.map_or(0, |state| state.lock_count);
    if failures >= FAMILY_PIN_MAX_FAILURES {
        let locked_until = now + pin_lock_duration(lock_count);
        return PinFailureOutcome {
            state: PinAttemptState {
                failures: 0,
                lock_count: lock_count + 1,
                locked_until: Some(locked_until),
            },
            locked_until: Some(locked_until),
            attempts_left: 0,
        };
    }
    PinFailureOutcome {
        state: PinAttemptState {
            failures,
            lock_count,
            locked_until: None,
        },
        locked_until: None,
        attempts_left: FAMILY_PIN_MAX_FAILURES - failures,
    }
}
