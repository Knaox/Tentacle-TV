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
    page(context, limit.clamp(1, 100), None).await
}

/// Une page : celles qui SUIVENT la notification `before` (serveur `notifications.paging`), ou les dernières.
async fn page(context: &CoreContext, limit: u32, before: Option<&str>) -> Result<Value, Refusal> {
    let limit = limit.to_string();
    let mut query = vec![("limit", limit.as_str())];
    query.extend(before.map(|id| ("before", id)));
    Ok(context.tentacle()?.get_with(&format!("{BASE}/"), &query).await?)
}

/// Ce que le serveur rend au plus en une fois, et combien de fois on lui redemande la suite.
const PAGE: u32 = 50;
const PAGES: usize = 20;

/// Le CENTRE se déroule : `limit` notifications, demandées à la suite les unes des autres au-delà d'une page. `unread` :
/// le compte des non lues, quand on ne montre qu'elles ; on descend alors jusqu'à les avoir toutes, `limit` au plus.
/// Un serveur sans pages ne rend que les dernières ; une suite refusée laisse montrer ce qui est déjà là.
pub async fn unrolled(context: &CoreContext, limit: u32, unread: Option<u32>) -> Result<Value, Refusal> {
    let paged = context.capabilities.server_has("notifications.paging");
    let limit = limit.max(1) as usize;
    let mut all: Vec<Value> = Vec::new();
    for turn in 0..PAGES {
        let missing = match unread {
            Some(count) => limit.min(count as usize).saturating_sub(unread_among(&all)),
            None => limit.saturating_sub(all.len()),
        };
        if turn > 0 && (missing == 0 || !paged) {
            break;
        }
        // À la recherche des non lues, on ne sait pas où elles sont : une page entière.
        let asked = if unread.is_some() {
            PAGE
        } else {
            (missing as u32).clamp(1, PAGE)
        };
        let before = all
            .last()
            .and_then(|row| row.get("id"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        if turn > 0 && before.is_none() {
            break;
        }
        let rows = match page(context, asked, before.as_deref()).await {
            Ok(Value::Array(rows)) => rows,
            Ok(_) => break,
            Err(refusal) if turn == 0 => return Err(refusal),
            Err(_) => break,
        };
        let last = rows.len() < asked as usize;
        all.extend(rows);
        if last {
            break;
        }
    }
    Ok(Value::Array(all))
}

fn unread_among(rows: &[Value]) -> usize {
    rows.iter()
        .filter(|row| row.get("read").and_then(Value::as_bool) == Some(false))
        .count()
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
