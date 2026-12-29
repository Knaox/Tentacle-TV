//! LES NOTIFICATIONS POUSSÉES du compte : ce dont il veut être prévenu (`/api/push/preferences`), l'inscription de cet
//! appareil, l'envoi d'essai. Seul un serveur Tentacle pousse ; l'autorisation du système reste à la plateforme.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::title_gate::external_titles_allowed;
use crate::family::FAMILY_PROFILES;
use crate::family::server::server_has_family;
use crate::host::HttpMethod;
use crate::library::remote::libraries::futures_pair;
use crate::session::Provider;

const PREFERENCES: &str = "/api/push/preferences";
const REGISTER: &str = "/api/push/register";
const TEST: &str = "/api/push/test";
/// Champ de la route du serveur, qui ne se renomme pas : « ce que vous aviez demandé est arrivé ».
const REQUESTED: &str = "seerAvailable";

/// Ce que l'on veut savoir ; `null` : ce serveur n'en parle pas, la ligne n'existe pas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HandheldPush {
    pub library_added: bool,
    /// Un titre demandé est arrivé : seulement si une extension sait en demander.
    pub requested_available: Option<bool>,
    pub tickets: bool,
    /// Les invitations de la famille.
    pub family: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HandheldPushTopic {
    LibraryAdded,
    RequestedAvailable,
    Tickets,
    Family,
}

impl HandheldPushTopic {
    fn field(self) -> &'static str {
        match self {
            Self::LibraryAdded => "libraryAdded",
            Self::RequestedAvailable => REQUESTED,
            Self::Tickets => "tickets",
            Self::Family => "family",
        }
    }
}

/// Lit la réponse ; un serveur d'avant ne rend pas toutes les clés : ses défauts sont ceux du serveur. PUR.
fn told(answer: &Value, requests: bool, family: bool) -> HandheldPush {
    let on = |name: &str, unset: bool| answer.get(name).and_then(Value::as_bool).unwrap_or(unset);
    HandheldPush {
        library_added: on("libraryAdded", false),
        requested_available: requests.then(|| on(REQUESTED, true)),
        tickets: on("tickets", true),
        family: family.then(|| on("family", true)),
    }
}

/// Une invitation à rejoindre une famille ne vient que d'un serveur Tentacle qui en a : celle d'un Jellyfin direct n'invite pas.
async fn invites(context: &CoreContext) -> bool {
    context.capabilities.provider_of(&FAMILY_PROFILES, context) == Some(Provider::Tentacle)
        && server_has_family(context).await
}

async fn view(context: &CoreContext, answer: &Value) -> HandheldPush {
    let (requests, family) = futures_pair(external_titles_allowed(context), invites(context)).await;
    told(answer, requests, family)
}

pub async fn read(context: &CoreContext) -> Result<HandheldPush, Refusal> {
    let server = context.tentacle()?;
    let known = futures_pair(external_titles_allowed(context), invites(context));
    let (answer, (requests, family)) = futures_pair(server.get::<Value>(PREFERENCES), known).await;
    Ok(told(&answer?, requests, family))
}

pub async fn set(context: &CoreContext, topic: HandheldPushTopic, on: bool) -> Result<HandheldPush, Refusal> {
    let body = json!({ topic.field(): on });
    let server = context.tentacle()?;
    let request = server.request(HttpMethod::Put, PREFERENCES, &[]).json(&body);
    let answer = server.send(request, PREFERENCES).await?;
    let answer: Value = serde_json::from_slice(&answer.body).unwrap_or(Value::Null);
    Ok(view(context, &answer).await)
}

/// Inscrit (ou rafraîchit) cet appareil ; `platform` : `ios` ou `android`.
pub async fn register(context: &CoreContext, token: &str, platform: &str) -> Result<(), Refusal> {
    let body = json!({ "token": token, "platform": platform });
    let _: Value = context.tentacle()?.post(REGISTER, &body).await?;
    Ok(())
}

/// L'envoi d'essai (serveur de développement, administrateur) : combien d'appareils l'ont reçu.
pub async fn test(context: &CoreContext) -> Result<u32, Refusal> {
    let answer: Value = context.tentacle()?.post(TEST, &json!({})).await?;
    let sent = answer.get("sent").and_then(Value::as_u64).unwrap_or(0);
    Ok(u32::try_from(sent).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_topic_this_server_does_not_have_is_not_there() {
        let push = told(&json!({ "libraryAdded": true, "seerAvailable": false }), false, true);
        assert_eq!(
            push,
            HandheldPush {
                library_added: true,
                requested_available: None,
                tickets: true,
                family: Some(true)
            }
        );
        assert_eq!(told(&json!({}), true, false).requested_available, Some(true));
    }
}
