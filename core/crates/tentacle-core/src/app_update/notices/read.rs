//! Ce que les avis lisent du serveur Tentacle. Rien sans lui, ni pour un compte qui n'administre pas ; une lecture refusée se
//! tait, elle n'invente pas une panne.

use serde_json::Value;

use super::AdminNoticeId;
use super::held::{Facts, KeyTrouble, TMDB_HINT};
use crate::accounts::account_hints;
use crate::app_update::server_notice::{ServerNoticeInput, ServerNoticeKind, server_notice};
use crate::app_update::server_notice_read::read_notice_for;
use crate::context::CoreContext;
use crate::host::sync::both;
use crate::session::SessionMode;

/// ⚠️ Les noms et les valeurs sont ceux du corps de `/api/admin/jellyfin-key`. « Injoignable » ne compte pas : un Jellyfin hors
/// ligne est déjà dit ailleurs.
fn key_trouble(health: &Value) -> Option<KeyTrouble> {
    match health["etat"].as_str()? {
        "revoquee" => Some(KeyTrouble::Revoked),
        "sansDroits" => Some(KeyTrouble::NoRights),
        "absente" => Some(KeyTrouble::Missing),
        _ => None,
    }
}

pub(super) async fn read(context: &CoreContext, min_server: &str, silent: &[AdminNoticeId]) -> Facts {
    let administers = context
        .session
        .current()
        .is_some_and(|session| session.mode != SessionMode::Direct && session.user.is_admin);
    let Some(server) = context.tentacle().ok().filter(|_| administers) else {
        return Facts::default();
    };
    let version = async {
        match crate::session::tentacle_version(context) {
            Some(version) => Some(version),
            None => server.get::<Value>("/api/config").await.ok()?["version"]
                .as_str()
                .map(str::to_owned),
        }
    };
    let news = async {
        if silent.contains(&AdminNoticeId::ServerNews) {
            return None;
        }
        let notice = read_notice_for(context, min_server).await?;
        (notice.kind == ServerNoticeKind::ServerNews).then_some(notice)
    };
    let admin = both(
        server.get::<Value>("/api/admin/jellyfin-key"),
        server.get::<Value>("/api/admin/metadata"),
    );
    let ((key, metadata), (hints, (version, news))) =
        both(admin, both(account_hints(context), both(version, news))).await;
    let hints = hints.ok();
    let unmasked = hints
        .as_ref()
        .is_some_and(|hints| !hints.dismissed.contains(&TMDB_HINT));
    Facts {
        key: key.ok().as_ref().and_then(key_trouble),
        outdated: server_notice(&ServerNoticeInput {
            server_version: version.as_deref(),
            min_server,
            is_admin: true,
            ..ServerNoticeInput::default()
        }),
        tmdb_missing: unmasked && metadata.is_ok_and(|metadata| metadata["tmdb"]["configured"] == false),
        news,
        known_hints: hints.map(|hints| hints.known).unwrap_or_default(),
    }
}
