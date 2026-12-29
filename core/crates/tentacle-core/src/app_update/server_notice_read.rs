//! Ce que la règle « serveur à mettre à jour » lit pour la session en cours — le pendant de
//! `useClientNotice` (part serveur) : la version et les capacités DÉCLARÉES (`/api/config`, relu),
//! le rôle du compte, le masquage du compte (rappel `serverUpdate`) et la dernière version
//! PUBLIÉE (`/api/admin/server-update`, administrateur seulement). En direct, il n'y a pas de
//! serveur Tentacle : rien.

use serde_json::Value;

use super::server_notice::{SERVER_NEWS_HINT, ServerNotice, ServerNoticeInput, server_notice};
use crate::accounts::account_hints;
use crate::admin::overview::CLIENT_MIN_SERVER;
use crate::capabilities::resolve_server_capabilities;
use crate::context::CoreContext;
use crate::session::SessionMode;

/// L'avis du moment ; `None` : rien à dire (pas administrateur, direct, serveur à jour, masqué…).
pub async fn read_server_notice(context: &CoreContext) -> Option<ServerNotice> {
    read_notice_for(context, CLIENT_MIN_SERVER).await
}

/// Le même, pour une app qui exige `min_server`.
pub(super) async fn read_notice_for(context: &CoreContext, min_server: &str) -> Option<ServerNotice> {
    let session = context.session.current()?;
    if session.mode == SessionMode::Direct || !session.user.is_admin {
        return None;
    }
    let server = context.tentacle().ok()?;
    let config = server.get::<Value>("/api/config").await.ok()?;
    let version = config.get("version").and_then(Value::as_str).map(str::to_owned);
    let capabilities = resolve_server_capabilities(&config);
    // Le masquage : lu, ou « aucun » quand le serveur ne sait pas le retenir.
    let dismissal = match account_hints(context).await {
        Ok(hints) if hints.dismissed.contains(&SERVER_NEWS_HINT) => Some(
            hints
                .marks
                .get(SERVER_NEWS_HINT)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        ),
        _ => None,
    };
    // La dernière publiée : inconnue si la route ne répond pas (le plafond est alors le serveur lui-même).
    let latest = server
        .get::<Value>("/api/admin/server-update")
        .await
        .ok()
        .and_then(|report| {
            report
                .pointer("/latest/version")
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
    server_notice(&ServerNoticeInput {
        server_version: version.as_deref(),
        min_server,
        is_admin: true,
        capabilities: Some(&capabilities),
        dismissal: Some(dismissal.as_deref()),
        latest_published: Some(latest.as_deref()),
    })
}
