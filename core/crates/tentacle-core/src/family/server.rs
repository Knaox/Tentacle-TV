//! La Famille AVEC un serveur Tentacle, par le moteur — pour les écrans qui
//! n'ont pas de TypeScript (web et bureau Dioxus) : la vue d'ensemble que rend
//! le serveur (`GET /api/family`) et ce que l'écran en offre (`client::reading`),
//! puis chaque geste par le NOM de sa route (`FAMILY_ROUTES` : méthode, chemin,
//! paramètres encodés). Le serveur décide de tout et revérifie chaque geste ;
//! son refus revient tel que le contrat le nomme (`family.*`), jamais un message brut.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::client::{FamilyOverview, FamilyReading, family_entry_shown, reading};
use super::pin_reminder::{
    FAMILY_PIN_HINT, FamilyPinReminder, FamilyPinReminderInput, PinReminderHints, family_pin_reminder,
};
use super::protocol::{family_error_of, known_family_error};
use super::routes::{family_path, family_route};
use crate::accounts::{account_hints, set_account_hint};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::TentacleError;

/// Une route que le contrat ne connaît pas, ou un paramètre manquant.
pub const REFUSAL_FAMILY_ROUTE: &str = "family_route_unknown";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilyServerIntent {
    /// Réglages › Famille avec un serveur : sa réponse, et ce que l'écran en offre.
    ServerFamily,
    /// Un geste par le nom de sa route (`invite`, `accept`, `createGuest`…).
    ServerCall {
        name: String,
        /// Les paramètres du chemin (`:userId`, `:familyId`).
        #[serde(default)]
        params: BTreeMap<String, String>,
        /// La requête (`q` des candidats, `platform` de « Qui regarde ? »).
        #[serde(default)]
        query: BTreeMap<String, String>,
        #[serde(default)]
        #[ts(type = "unknown")]
        body: Option<Value>,
    },
    /// La proposition du code PIN à la connexion (K-18) : la Famille et les rappels du compte,
    /// lus ensemble — `startup` dit si la fenêtre paraît (`pin_startup`).
    PinProposal,
    /// « Ne plus afficher » : le rappel `familyPin` masqué pour le COMPTE.
    PinProposalDismiss,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ServerFamily {
    /// La réponse du serveur, telle quelle (profils, invitations, réglages).
    #[ts(type = "unknown")]
    pub overview: Value,
    /// Ce que l'écran en offre (gestes permis, rôle, comptes).
    pub reading: FamilyReading,
    /// Les limites EN VIGUEUR (`limits` de la réponse ; sinon les plafonds du contrat) : jamais
    /// « x / 6 profils » écrit par l'écran (la limite se règle depuis `family.profilesLimit`).
    pub limits: ServerFamilyLimits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ServerFamilyLimits {
    #[ts(type = "number")]
    pub max_profiles: i64,
    #[ts(type = "number")]
    pub max_guests: i64,
}

/// Les limites d'une vue d'ensemble. Règle PURE.
pub fn server_family_limits(overview: &FamilyOverview) -> ServerFamilyLimits {
    ServerFamilyLimits {
        max_profiles: overview.max_profiles(),
        max_guests: overview
            .limits
            .map_or(super::limits::FAMILY_MAX_GUESTS, |limits| limits.max_guests),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyServerAnswer {
    /// Rien : ce serveur n'a pas de Famille.
    ServerFamily(Option<Box<ServerFamily>>),
    ServerCall(#[ts(type = "unknown")] Value),
    PinProposal(FamilyPinReminder),
    /// Le rappel reste-t-il à proposer d'après la liste que le serveur rend ? (faux : masqué.)
    PinProposalDismiss(bool),
}

fn method_of(name: &str) -> HttpMethod {
    match name {
        "POST" => HttpMethod::Post,
        "PUT" => HttpMethod::Put,
        "DELETE" => HttpMethod::Delete,
        "PATCH" => HttpMethod::Patch,
        _ => HttpMethod::Get,
    }
}

/// Le refus du serveur : le code de la Famille s'il en porte un, sinon celui du statut.
fn refusal_of(status: u16, body: &[u8]) -> Refusal {
    // Le serveur répond `{ code, message, … }` (`sendFamilyFailure`) ; `error` : une forme d'avant.
    let code = serde_json::from_slice::<Value>(body).ok().and_then(|value| {
        family_error_of(&value)
            .and_then(|error| known_family_error(&error.code))
            .or_else(|| value.get("error").and_then(Value::as_str).and_then(known_family_error))
    });
    code.map_or_else(|| TentacleError::from_status(status).into(), Refusal)
}

/// Un appel d'une route de la Famille ; la réponse lue en JSON (`null` : vide).
pub(super) async fn call(
    context: &CoreContext,
    name: &str,
    params: &BTreeMap<String, String>,
    query: &BTreeMap<String, String>,
    body: Option<&Value>,
) -> Result<Value, Refusal> {
    let spec = family_route(name).ok_or(Refusal(REFUSAL_FAMILY_ROUTE))?;
    let pairs: Vec<(&str, &str)> = params
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    let path = family_path(name, &pairs).ok_or(Refusal(REFUSAL_FAMILY_ROUTE))?;
    let server = context.tentacle()?;
    let query: Vec<(&str, &str)> = query
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    let mut request = server.request(method_of(spec.method), &path, &query);
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Err(refusal_of(response.status, &response.body));
    }
    Ok(serde_json::from_slice(&response.body).unwrap_or(Value::Null))
}

/// L'entrée « Famille » des réglages se montre-t-elle (`familyEntryShown`) ? Une famille, une
/// invitation encore valable, ou un geste possible. `None` : on ne sait pas (le serveur n'a pas
/// répondu) — l'entrée reste, comme dans l'ancien web (`familyEntry !== false`).
pub async fn server_family_entry_shown(context: &CoreContext) -> Option<bool> {
    match call(context, "overview", &BTreeMap::new(), &BTreeMap::new(), None).await {
        Ok(raw) => {
            let overview: Option<FamilyOverview> = serde_json::from_value(raw).ok();
            Some(family_entry_shown(overview.as_ref(), context.now_ms()))
        }
        Err(Refusal("server_not_found")) => Some(false),
        Err(_) => None,
    }
}

/// « Posez votre code PIN », pour la session en cours : la vue d'ensemble de la Famille et les
/// rappels du compte, passés à la règle (`family_pin_reminder`). Un serveur d'avant la Famille :
/// rien, sans erreur.
async fn pin_proposal(context: &CoreContext) -> Result<FamilyPinReminder, Refusal> {
    let raw = match call(context, "overview", &BTreeMap::new(), &BTreeMap::new(), None).await {
        Ok(raw) => raw,
        Err(Refusal("server_not_found")) => return Ok(FamilyPinReminder::default()),
        Err(refusal) => return Err(refusal),
    };
    let hints = account_hints(context).await?;
    let owned = |list: &[&'static str]| list.iter().map(|hint| (*hint).to_owned()).collect();
    Ok(family_pin_reminder(&FamilyPinReminderInput {
        // Une vue d'ensemble d'une autre forme (serveur d'avant le code PIN) : pas de rappel.
        overview: serde_json::from_value(raw).ok(),
        hints: Some(PinReminderHints {
            dismissed: owned(&hints.dismissed),
            known: owned(&hints.known),
        }),
        user_id: context.session.user_id(),
    }))
}

pub async fn handle_server(context: &CoreContext, intent: FamilyServerIntent) -> Result<FamilyServerAnswer, Refusal> {
    match intent {
        FamilyServerIntent::PinProposal => Ok(FamilyServerAnswer::PinProposal(pin_proposal(context).await?)),
        FamilyServerIntent::PinProposalDismiss => {
            let hints = set_account_hint(context, FAMILY_PIN_HINT, true, None).await?;
            Ok(FamilyServerAnswer::PinProposalDismiss(
                !hints.dismissed.contains(&FAMILY_PIN_HINT),
            ))
        }
        FamilyServerIntent::ServerFamily => {
            let raw = match call(context, "overview", &BTreeMap::new(), &BTreeMap::new(), None).await {
                Ok(raw) => raw,
                // Un serveur d'avant la Famille : pas de Famille, sans erreur.
                Err(Refusal("server_not_found")) => return Ok(FamilyServerAnswer::ServerFamily(None)),
                Err(refusal) => return Err(refusal),
            };
            let Ok(overview) = serde_json::from_value(raw.clone()) else {
                return Err(Refusal("server_unreadable"));
            };
            let viewer = context.session.user_id();
            let capabilities: Vec<String> = context.capabilities.server().into_iter().map(str::to_owned).collect();
            let reading = reading(&overview, viewer.as_deref(), None, &capabilities, context.now_ms());
            Ok(FamilyServerAnswer::ServerFamily(Some(Box::new(ServerFamily {
                overview: raw,
                limits: server_family_limits(&overview),
                reading,
            }))))
        }
        FamilyServerIntent::ServerCall {
            name,
            params,
            query,
            body,
        } => Ok(FamilyServerAnswer::ServerCall(
            call(context, &name, &params, &query, body.as_ref()).await?,
        )),
    }
}

#[cfg(test)]
mod refusal_tests {
    use super::refusal_of;

    #[test]
    fn a_family_refusal_keeps_its_code() {
        let body = br#"{"code":"family.manage_locked","message":"PIN requis"}"#;
        assert_eq!(refusal_of(403, body).0, "family.manage_locked");
        assert_eq!(
            refusal_of(403, br#"{"error":"family.not_owner"}"#).0,
            "family.not_owner"
        );
        assert_ne!(refusal_of(403, br#"{"message":"Forbidden"}"#).0, "family.manage_locked");
    }
}
