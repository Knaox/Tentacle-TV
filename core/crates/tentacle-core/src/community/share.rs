//! Le PARTAGE (serveur seulement : `/api/share/*`, contrat gelé) — les liens de
//! Ma liste, des titres aimés et des statistiques ; la vue publique d'un lien.
//! Portage des appels de `useShareLink.ts` et `useStatsShare.ts` ; le cœur relaie.

use serde_json::{Value, json};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::text::encode_uri_component;

const BASE: &str = "/api/share";

/// La liste partagée : Ma liste (`watchlist`) ou les titres aimés (`likes`).
fn kind_base(likes: bool) -> &'static str {
    if likes { "/likes" } else { "" }
}

/// Le droit « Partage public » du compte (`/access`) ; un serveur d'avant ne le gouverne pas : oui.
pub async fn access(context: &CoreContext) -> Result<bool, Refusal> {
    if !context.capabilities.server_has("share.publicRight") {
        return Ok(true);
    }
    let body: Value = context.tentacle()?.get(&format!("{BASE}/access")).await?;
    Ok(body.get("publicSharing").and_then(Value::as_bool).unwrap_or(false))
}

/// Mon lien de partage (ou `null`).
pub async fn mine(context: &CoreContext, likes: bool) -> Result<Value, Refusal> {
    Ok(context
        .tentacle()?
        .get(&format!("{BASE}{}/mine", kind_base(likes)))
        .await?)
}

pub async fn create(context: &CoreContext, likes: bool) -> Result<Value, Refusal> {
    Ok(context
        .tentacle()?
        .post(&format!("{BASE}{}/", kind_base(likes)), &json!({}))
        .await?)
}

pub async fn revoke(context: &CoreContext, likes: bool) -> Result<(), Refusal> {
    let path = format!("{BASE}{}/", kind_base(likes));
    context
        .tentacle()?
        .write(HttpMethod::Delete, &path, None::<&Value>)
        .await?;
    Ok(())
}

/// Le détail public d'un titre d'une liste partagée.
pub async fn item(context: &CoreContext, token: &str, item_id: &str) -> Result<Value, Refusal> {
    let path = format!(
        "{BASE}/{}/item/{}",
        encode_uri_component(token),
        encode_uri_component(item_id)
    );
    // Un visiteur sans session : le serveur de la page, sans jeton.
    Ok(super::share_view::server(context)?.get(&path).await?)
}

/// Le lien des statistiques du propriétaire.
pub async fn stats_mine(context: &CoreContext) -> Result<Value, Refusal> {
    Ok(context.tentacle()?.get(&format!("{BASE}/stats/mine")).await?)
}

pub async fn stats_save(context: &CoreContext, period: &str, time_zone: &str) -> Result<Value, Refusal> {
    let body = json!({ "period": period, "tz": time_zone });
    Ok(context.tentacle()?.post(&format!("{BASE}/stats"), &body).await?)
}

pub async fn stats_revoke(context: &CoreContext) -> Result<(), Refusal> {
    context
        .tentacle()?
        .write(HttpMethod::Delete, &format!("{BASE}/stats"), None::<&Value>)
        .await?;
    Ok(())
}
