//! Le REST de Watch Together sur le serveur Tentacle (`/api/watch-together/*`,
//! contrat GELÉ) — les mêmes appels que `useWatchTogetherApi.ts`.

use serde::Deserialize;
use serde_json::{Value, json};

use super::super::model::{WtElsewhere, WtInvite, WtRoomState};
use super::super::presentation::WtAccess;
use crate::context::CoreContext;
use crate::door::Refusal;

const BASE: &str = "/api/watch-together";

fn path(tail: &str) -> String {
    format!("{BASE}{tail}")
}

/// Un compte qu'on peut inviter (`GET /users`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtInvitableUser")]
pub struct InvitableUser {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub has_avatar: bool,
    /// Le repère de sa photo (`WtMember::avatar_tag`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_tag: Option<String>,
    #[serde(default)]
    pub is_online: bool,
}

/// Le groupe de l'appareil, ou rien. Un serveur d'avant disait « pas de groupe » par un 404.
pub async fn my_group(context: &CoreContext) -> Result<Option<WtRoomState>, Refusal> {
    match context.tentacle()?.get::<Option<WtRoomState>>(&path("/group")).await {
        Ok(room) => Ok(room),
        Err(error) if error.status() == Some(404) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub async fn my_invites(context: &CoreContext) -> Result<Vec<WtInvite>, Refusal> {
    Ok(context.tentacle()?.get(&path("/invites")).await?)
}

pub async fn elsewhere(context: &CoreContext) -> Result<Option<WtElsewhere>, Refusal> {
    Ok(context.tentacle()?.get(&path("/group/elsewhere")).await?)
}

/// L'accès du compte : `/access` si le serveur le déclare, sinon celui d'avant (créer et rejoindre).
pub async fn access(context: &CoreContext) -> Result<WtAccess, Refusal> {
    if !context.capabilities.server_has("watchTogether.access") {
        return Ok(WtAccess::Full);
    }
    let body: Value = context.tentacle()?.get(&path("/access")).await?;
    Ok(serde_json::from_value(body["access"].clone()).unwrap_or(WtAccess::None))
}

pub async fn create(context: &CoreContext, item_id: Option<&str>) -> Result<WtRoomState, Refusal> {
    let body = item_id.map_or_else(|| json!({}), |item_id| json!({ "itemId": item_id }));
    Ok(context.tentacle()?.post(&path("/group"), &body).await?)
}

pub async fn invite(context: &CoreContext, user_ids: &[String]) -> Result<Vec<String>, Refusal> {
    let body: Value = context
        .tentacle()?
        .post(&path("/group/invites"), &json!({ "userIds": user_ids }))
        .await?;
    Ok(serde_json::from_value(body["invited"].clone()).unwrap_or_default())
}

/// Accepter rend la salle rejointe ; refuser, rien.
pub async fn respond(context: &CoreContext, invite_id: &str, accept: bool) -> Result<Option<WtRoomState>, Refusal> {
    let tail = format!("/invites/{}/respond", crate::text::encode_uri_component(invite_id));
    let body: Value = context
        .tentacle()?
        .post(&path(&tail), &json!({ "accept": accept }))
        .await?;
    Ok(body
        .get("groupId")
        .is_some()
        .then(|| serde_json::from_value(body).ok())
        .flatten())
}

pub async fn leave(context: &CoreContext) -> Result<(), Refusal> {
    let _: Value = context.tentacle()?.post(&path("/group/leave"), &json!({})).await?;
    Ok(())
}

pub async fn join_here(context: &CoreContext) -> Result<WtRoomState, Refusal> {
    Ok(context.tentacle()?.post(&path("/group/join-here"), &json!({})).await?)
}

pub async fn arrive(context: &CoreContext) -> Result<WtRoomState, Refusal> {
    Ok(context.tentacle()?.post(&path("/group/arrive"), &json!({})).await?)
}

pub async fn kick(context: &CoreContext, user_id: &str) -> Result<(), Refusal> {
    let _: Value = context
        .tentacle()?
        .post(&path("/group/kick"), &json!({ "userId": user_id }))
        .await?;
    Ok(())
}

pub async fn invitable_users(context: &CoreContext) -> Result<Vec<InvitableUser>, Refusal> {
    Ok(context.tentacle()?.get(&path("/users")).await?)
}
