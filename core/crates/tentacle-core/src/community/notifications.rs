//! Les NOTIFICATIONS de l'application. Avec un serveur Tentacle, la cloche est
//! la sienne (`/api/notifications/*`, contrat gelé — les appels de
//! `useNotifications.ts`, relayés) et ses annonces sont INSTANTANÉES (push).
//! En direct, il n'y a pas de cloche : les nouveautés de la bibliothèque sont
//! vérifiées EN DIFFÉRÉ (`discovery.checkAdditions`, quand l'hôte réveille le
//! cœur), et l'hôte pose une notification locale.

use serde_json::{Value, json};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::text::encode_uri_component;

const BASE: &str = "/api/notifications";

/// Les dernières notifications (au plus `limit`, 1 à 100).
pub async fn list(context: &CoreContext, limit: u32) -> Result<Value, Refusal> {
    let limit = limit.clamp(1, 100).to_string();
    Ok(context
        .tentacle()?
        .get_with(&format!("{BASE}/"), &[("limit", limit.as_str())])
        .await?)
}

pub async fn unread_count(context: &CoreContext) -> Result<u32, Refusal> {
    let body: Value = context.tentacle()?.get(&format!("{BASE}/unread-count")).await?;
    Ok(body.get("count").and_then(Value::as_u64).unwrap_or(0) as u32)
}

pub async fn mark_read(context: &CoreContext, id: Option<&str>) -> Result<(), Refusal> {
    let path = match id {
        Some(id) => format!("{BASE}/{}/read", encode_uri_component(id)),
        None => format!("{BASE}/read-all"),
    };
    context
        .tentacle()?
        .write(HttpMethod::Post, &path, None::<&Value>)
        .await?;
    Ok(())
}

/// Supprime ces notifications ; `None` : toutes.
pub async fn delete(context: &CoreContext, ids: Option<&[String]>) -> Result<(), Refusal> {
    let tentacle = context.tentacle()?;
    match ids {
        Some([id]) => {
            let path = format!("{BASE}/{}", encode_uri_component(id));
            tentacle.write(HttpMethod::Delete, &path, None::<&Value>).await?;
        }
        Some(ids) => {
            let body = json!({ "ids": ids });
            tentacle
                .write(HttpMethod::Delete, &format!("{BASE}/batch"), Some(&body))
                .await?;
        }
        None => {
            tentacle
                .write(HttpMethod::Delete, &format!("{BASE}/all"), None::<&Value>)
                .await?
        }
    }
    Ok(())
}
