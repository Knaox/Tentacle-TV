//! Les TICKETS de support (serveur seulement : `/api/tickets/*`, contrat gelé)
//! — les mêmes appels que `api-client/hooks/useTickets.ts`. Le cœur relaie ;
//! les formes traversent telles que le serveur les écrit.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;

const BASE: &str = "/api/tickets";

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TicketMessage {
    pub id: String,
    pub ticket_id: String,
    pub jellyfin_user_id: String,
    pub username: String,
    pub is_admin: bool,
    pub body: String,
    pub created_at: String,
}

/// Un ticket ; `category` et `status` restent des TEXTES (un serveur plus récent peut en dire un autre).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SupportTicket")]
pub struct Ticket {
    pub id: String,
    pub jellyfin_user_id: String,
    pub username: String,
    pub subject: String,
    /// `general`, `bug`, `feature`, `account`.
    pub category: String,
    /// `open`, `in_progress`, `resolved`, `closed`.
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub media_item_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub media_item_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub messages: Option<Vec<TicketMessage>>,
    /// Le nombre de messages (`_count.messages`).
    #[serde(default, rename = "_count", skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "{ messages: number }")]
    pub count: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TicketsPage {
    pub results: Vec<Ticket>,
    pub total: f64,
    pub page: f64,
    pub total_pages: f64,
}

/// Les miens (`mine`) ou tous (`all`, administrateur), filtrés par statut, paginés.
pub async fn list(
    context: &CoreContext,
    all: bool,
    status: Option<&str>,
    page: u32,
    limit: u32,
) -> Result<TicketsPage, Refusal> {
    let path = if all { format!("{BASE}/all") } else { format!("{BASE}/") };
    let (page, limit) = (page.max(1).to_string(), limit.clamp(1, 200).to_string());
    let mut query = vec![("page", page.as_str()), ("limit", limit.as_str())];
    if let Some(status) = status {
        query.push(("status", status));
    }
    Ok(context.tentacle()?.get_with(&path, &query).await?)
}

pub async fn detail(context: &CoreContext, id: &str) -> Result<Ticket, Refusal> {
    Ok(context.tentacle()?.get(&path(id, "")).await?)
}

fn path(id: &str, tail: &str) -> String {
    format!("{BASE}/{}{tail}", crate::text::encode_uri_component(id))
}

pub struct NewTicket<'a> {
    pub subject: &'a str,
    pub category: Option<&'a str>,
    pub body: &'a str,
    pub media_item_id: Option<&'a str>,
    pub media_item_name: Option<&'a str>,
}

pub async fn create(context: &CoreContext, ticket: NewTicket<'_>) -> Result<Ticket, Refusal> {
    let mut body = json!({ "subject": ticket.subject, "body": ticket.body });
    for (key, value) in [
        ("category", ticket.category),
        ("mediaItemId", ticket.media_item_id),
        ("mediaItemName", ticket.media_item_name),
    ] {
        if let Some(value) = value {
            body[key] = json!(value);
        }
    }
    Ok(context.tentacle()?.post(&format!("{BASE}/"), &body).await?)
}

pub async fn reply(context: &CoreContext, id: &str, body: &str) -> Result<TicketMessage, Refusal> {
    Ok(context
        .tentacle()?
        .post(&path(id, "/reply"), &json!({ "body": body }))
        .await?)
}

/// L'auteur ferme son ticket en disant pourquoi (motif versé au fil).
pub async fn close(context: &CoreContext, id: &str, reason: &str) -> Result<Ticket, Refusal> {
    Ok(context
        .tentacle()?
        .post(&path(id, "/close"), &json!({ "reason": reason }))
        .await?)
}

/// Administration : le statut d'un ticket.
pub async fn set_status(context: &CoreContext, id: &str, status: &str) -> Result<(), Refusal> {
    let tentacle = context.tentacle()?;
    tentacle
        .write(
            HttpMethod::Patch,
            &path(id, "/status"),
            Some(&json!({ "status": status })),
        )
        .await?;
    Ok(())
}

/// Administration : supprime des tickets (messages et notifications compris).
pub async fn delete(context: &CoreContext, ids: &[String]) -> Result<(), Refusal> {
    let tentacle = context.tentacle()?;
    tentacle
        .write(
            HttpMethod::Delete,
            &format!("{BASE}/batch"),
            Some(&json!({ "ids": ids })),
        )
        .await?;
    Ok(())
}
