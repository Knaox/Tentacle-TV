//! CE QUI N'A PAS MARCHÉ À L'ENTRÉE, en mots de spectateur — jamais un code, jamais un message brut : une connexion refusée (par le
//! serveur, par Jellyfin en direct, par le moteur avant eux), une inscription, une adresse qui n'a rien donné. Les phrases sont
//! des clés de l'interface, dans l'ordre où les dire. Portage de `signInCause.ts` et `entryWords.ts` (mobile), sur la chaîne
//! commune des erreurs (`playback/problems`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::identify::Identified;
use crate::accounts::access::AccountConnectRefusalBody;
use crate::accounts::signup::REGISTER_REFUSALS;
use crate::playback::problems::{
    DescribeProblemInput, ProblemCause, ProblemContext, ProblemModel, ProblemValue, classify_problem, describe_problem,
};
use crate::playback::recovery::PlaybackFailureTarget;

/// Une phrase : sa clé, et ce qu'elle nomme.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ConnectWords")]
pub struct Words {
    pub key: String,
    #[ts(type = "Record<string, string | number>")]
    pub values: BTreeMap<String, Value>,
}

impl Words {
    fn plain(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            values: BTreeMap::new(),
        }
    }
}

/// À quelle porte on frappait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectPlace")]
pub enum Place {
    /// La connexion d'un serveur Tentacle.
    Server,
    /// Un Jellyfin, en direct.
    Jellyfin,
    /// « Créer mon compte ».
    Register,
}

/// L'échec : le code du refus de la porte, ou le refus que le serveur a rendu (`session/loginRefused`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, rename = "ConnectFailure", optional_fields = nullable)]
pub struct Failure {
    pub code: Option<String>,
    pub status: Option<u16>,
    pub refusal: Option<AccountConnectRefusalBody>,
}

/// Les phrases à dire, et le problème qu'elles racontent quand il est du modèle commun (le journal local le garde).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ConnectFailureWords")]
pub struct FailureWords {
    pub lines: Vec<Words>,
    pub problem: Option<Box<ProblemModel>>,
}

/// La cause d'une connexion refusée par la porte, avant ou sans réponse lisible du serveur.
fn cause_of_code(code: &str) -> ProblemCause {
    match code {
        "invalid_credentials" => ProblemCause::WrongCredentials,
        "account_refused" => ProblemCause::NotAllowed,
        "timeout" => ProblemCause::ServerTimeout,
        "tls" => ProblemCause::Certificate,
        "jellyfin_unavailable" => ProblemCause::JellyfinUnreachable,
        "jellyfin_error" | "jellyfin_unreadable" => ProblemCause::JellyfinError,
        "server_error" | "server_unavailable" => ProblemCause::ServerError,
        "server_unreadable" => ProblemCause::NotTentacle,
        _ => ProblemCause::ServerUnreachable,
    }
}

/// `signInProblemCause` : le serveur a répondu non — le compte d'abord, puis le statut.
fn cause_of_status(status: u16, refusal: Option<&AccountConnectRefusalBody>) -> ProblemCause {
    match (refusal.map(|refusal| refusal.code), status) {
        (Some("account_disabled"), _) => ProblemCause::AccountDisabled,
        (Some("account_locked_out"), _) => ProblemCause::AccountLockedOut,
        (Some("account_outside_schedule"), _) => ProblemCause::AccountOutsideSchedule,
        (Some("account_max_sessions"), _) => ProblemCause::AccountMaxSessions,
        (Some(_), _) => ProblemCause::NotAllowed,
        (None, 429) => ProblemCause::TooManyAttempts,
        (None, 400 | 401) => ProblemCause::WrongCredentials,
        (None, status) => classify_problem(&crate::playback::problems::RawProblem {
            status: Some(f64::from(status)),
            message: Some(format!("HTTP {status}")),
            target: Some(PlaybackFailureTarget::Relayed),
            ..Default::default()
        }),
    }
}

/// La raison, puis son aide.
fn told(cause: ProblemCause, context: ProblemContext) -> FailureWords {
    let model = describe_problem(&DescribeProblemInput {
        cause,
        context,
        availability: None,
        details: None,
        values: None,
        presentation: None,
    });
    let values: BTreeMap<String, Value> = model
        .values
        .iter()
        .filter_map(|(name, value): (&String, &ProblemValue)| Some((name.clone(), serde_json::to_value(value).ok()?)))
        .collect();
    let keys = std::iter::once(&model.reason_key).chain(model.hint_key.as_ref());
    let lines = keys
        .map(|key| Words {
            key: key.clone(),
            values: values.clone(),
        })
        .collect();
    FailureWords {
        lines,
        problem: Some(Box::new(model)),
    }
}

fn only(key: &str) -> FailureWords {
    FailureWords {
        lines: vec![Words::plain(key)],
        problem: None,
    }
}

/// `connect/failureWords` — PUR.
pub fn failure_words(failure: &Failure, place: Place) -> FailureWords {
    let code = failure.code.as_deref().unwrap_or_default();
    match place {
        // La connexion en direct parle de Jellyfin ; le reste se dit comme pour un serveur Tentacle.
        Place::Jellyfin if code == "account_refused" => return only("auth:directAccountRefused"),
        Place::Jellyfin if matches!(code, "unreachable" | "timeout" | "jellyfin_unavailable") => {
            return only("auth:jellyfinUnavailable");
        }
        // Un serveur d'avant refuse sans dire quoi : la phrase dit au moins quoi vérifier.
        Place::Register if code == "register_invalid" => return only("auth:signUpRefused"),
        Place::Register if code == "account_creation_failed" => return only("auth:signUpFailed"),
        Place::Register if code == "rate_limited" || REGISTER_REFUSALS.contains(&code) => {
            return only(&format!("auth:registerRefusal.{code}"));
        }
        _ => {}
    }
    let cause = match failure.status {
        Some(status) => cause_of_status(status, failure.refusal.as_ref()),
        None => cause_of_code(code),
    };
    told(cause, ProblemContext::SignIn)
}

/// Pourquoi l'adresse tapée n'a rien donné : un Jellyfin trop ancien ou qui démarre, sinon la cause du réseau et quoi faire. PUR.
pub(super) fn address_words(found: &Identified) -> Vec<Words> {
    let problem = found.jellyfin_problem.as_ref();
    match problem.map(|problem| (problem.cause.as_str(), problem.version.as_deref())) {
        Some(("jellyfin_too_old", version)) => {
            let values = [("version", version.unwrap_or("?")), ("min", found.min_version.as_str())];
            return vec![Words {
                key: "pairing:directTooOld".to_owned(),
                values: values.map(|(name, value)| (name.to_owned(), Value::from(value))).into(),
            }];
        }
        Some(("jellyfin_starting", _)) => return vec![Words::plain("pairing:directStarting")],
        _ => {}
    }
    // Là où la connexion directe existe, une adresse muette n'est pas forcément un serveur Tentacle.
    if found.direct_offered && found.cause != Some("certificate") {
        let heard = found.cause == Some("notTentacle");
        return vec![Words::plain(if heard {
            "auth:serverNotFoundRetry"
        } else {
            "auth:cannotReachServer"
        })];
    }
    let cause = match found.cause {
        Some("certificate") => ProblemCause::Certificate,
        Some("serverTimeout") => ProblemCause::ServerTimeout,
        Some("notTentacle") => ProblemCause::NotTentacle,
        Some("serverError") => ProblemCause::ServerError,
        _ => ProblemCause::ServerUnreachable,
    };
    told(cause, ProblemContext::Connect).lines
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
