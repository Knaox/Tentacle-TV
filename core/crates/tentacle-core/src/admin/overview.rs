//! La VUE D'ENSEMBLE de l'administration, lue par le cœur : les routes du
//! serveur (les mêmes que l'ancien web, `useAdminAttention.ts`), résumées
//! par les lecteurs d'`attentionSources.ts`, puis jugées par le modèle
//! (`attention`). L'écran ne reçoit que le modèle prêt à afficher, et le
//! contexte de ses phrases.
//!
//! Une lecture qui échoue vaut `null` (le modèle l'ignore), jamais une erreur
//! levée : la vue d'ensemble dit ce qu'elle sait. Serveur seulement.

use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::attention::{AdminAttention, AttentionSources, Dismissed, build_admin_attention};
use super::links::{LinkCheckVerdict, ServerLinksReport, evaluate_server_links};
use super::server_update::commands::{ServerInstall, ServerUpdateCommands, build_update_commands};
use super::server_update::{ServerUpdateInput, ServerUpdateStatus, ServerUpdateVerdict, resolve_server_update};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::remote::fetch::join_all;

/// `minServer` de CE client (versions.json) : ce que l'application exige du serveur.
pub const CLIENT_MIN_SERVER: &str = "1.23.0";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminOverview {
    pub attention: AdminAttention,
    /// L'adresse de Jellyfin essayée, pour « Jellyfin ne répond pas ».
    pub jellyfin_url: Option<String>,
    pub jellyfin_version: Option<String>,
    pub server_current: Option<String>,
    pub server_update: Option<ServerUpdateVerdict>,
    /// La commande à copier, quand une mise à jour est conseillée ou obligatoire.
    pub update_commands: Option<ServerUpdateCommands>,
    pub links: Option<Vec<LinkCheckVerdict>>,
    /// L'état de Jellyfin et de la base n'a pas pu se lire.
    pub services_failed: bool,
    /// Les rapports bruts, pour les sections qui les détaillent.
    #[ts(type = "unknown")]
    pub server_update_report: Option<Value>,
    #[ts(type = "unknown")]
    pub jellyfin_setup: Option<Value>,
    #[ts(type = "unknown")]
    pub database_migration: Option<Value>,
}

type Read<'a> = Pin<Box<dyn Future<Output = Option<Value>> + 'a>>;

fn read<'a>(context: &'a CoreContext, path: &'static str) -> Read<'a> {
    Box::pin(async move {
        let server = context.tentacle().ok()?;
        server.get::<Value>(path).await.ok()
    })
}

fn text(value: &Value, pointer: &str) -> Option<String> {
    value.pointer(pointer).and_then(Value::as_str).map(str::to_owned)
}

/// `GET /api/admin/services` → Jellyfin relié, et la base (`readServicesAttention`).
fn services_attention(raw: &Value) -> Option<(Value, Option<String>, bool)> {
    let jf = raw.get("jellyfin").filter(|v| v.is_object())?;
    let database = raw.get("database").filter(|v| v.is_object())?;
    let url = jf
        .get("url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(str::to_owned);
    let link = match jf.get("status").and_then(Value::as_str) {
        Some("connected") => json!({ "state": "connected" }),
        Some("disconnected") => {
            let mut missing = Vec::new();
            if url.is_none() {
                missing.push("url");
            }
            if url.is_some() || jf.get("apiKeyConfigured") == Some(&Value::Bool(false)) {
                missing.push("key");
            }
            json!({ "state": "not-configured", "missing": missing })
        }
        Some("error") if jf.get("error").and_then(Value::as_str) == Some("jellyfin-rejected") => {
            let reason = if jf.get("httpStatus").and_then(Value::as_u64) == Some(403) {
                "no-rights"
            } else {
                "revoked"
            };
            json!({ "state": "rejected", "reason": reason })
        }
        Some("error") => {
            let health = jf.pointer("/health/state").and_then(Value::as_str);
            match health.filter(|h| matches!(*h, "restarting" | "shutting-down" | "starting" | "down")) {
                Some(health) => json!({ "state": "unreachable", "health": health }),
                None => json!({ "state": "unreachable" }),
            }
        }
        _ => Value::Null,
    };
    let down = database.get("status").and_then(Value::as_str) == Some("error");
    Some((link, url, down))
}

/// L'état de la clé, tel que `/api/admin/jellyfin-key` le dit (en français : c'est le contrat,
/// champ `etat` — `readAdminKeyHealth`).
fn admin_key(raw: &Value) -> Value {
    match raw.get("etat").and_then(Value::as_str) {
        Some("ok") => json!("ok"),
        Some("revoquee") => json!("revoked"),
        Some("sansDroits") => json!("no-rights"),
        Some("absente") => json!("missing"),
        Some("injoignable") => json!("unreachable"),
        _ => Value::Null,
    }
}

/// Les extensions activées que ce serveur refuse de charger (`readRefusedExtensions`).
fn refused_extensions(raw: &Value) -> Value {
    let Some(plugins) = raw.as_array() else {
        return Value::Null;
    };
    let refused: Vec<String> = plugins
        .iter()
        .filter(|p| p.get("enabled") == Some(&Value::Bool(true)))
        .filter(|p| p.pointer("/serverModule/refusal").and_then(Value::as_str) == Some("sqliteUnsupported"))
        .map(|p| {
            let name = text(p, "/name").unwrap_or_else(|| {
                p.get("pluginId")
                    .map_or("?".to_owned(), |id| id.as_str().map_or(id.to_string(), str::to_owned))
            });
            match text(p, "/version") {
                Some(version) => format!("{name} {version}"),
                None => name,
            }
        })
        .collect();
    json!(refused)
}

/// La migration de la base, résumée (`migrationAttention`).
fn migration_attention(raw: &Value) -> Value {
    let changed = (raw.pointer("/sourceCheck/status").and_then(Value::as_str) == Some("changed"))
        .then(|| raw.pointer("/sourceCheck/why").cloned())
        .flatten()
        .unwrap_or(Value::Null);
    let phase = raw.pointer("/cache/phase").and_then(Value::as_str);
    json!({
        "legacy": raw.get("legacy"), "sourceConfigured": raw.get("sourceConfigured"), "sourceChanged": changed,
        "cacheDone": matches!(phase, Some("done" | "none")), "removal": raw.pointer("/removal/kind"),
    })
}

fn dismissed(hints: Option<&[&'static str]>) -> Dismissed {
    let Some(hints) = hints else {
        return Dismissed::default();
    };
    let has = |hint: &str| Some(hints.contains(&hint));
    Dismissed {
        public_url: has("adminPublicUrl"),
        tmdb_key: has("adminTmdbKey"),
        jellyfin: has("adminJellyfin"),
        segment_plugins: has("adminSegmentPlugins"),
        direct_play: has("adminDirectPlay"),
        remove_mariadb: has("adminRemoveMariadb"),
    }
}

/// La vue d'ensemble, lue d'un coup. Les masquages qui n'ont pas pu se lire
/// laissent la recommandation se montrer (l'ancien web attendait huit secondes).
pub async fn admin_overview(context: &CoreContext) -> Result<AdminOverview, Refusal> {
    context.tentacle()?;
    let with_migration = context.capabilities.server_has("server.databaseMigration");
    let reads = join_all(vec![
        read(context, "/api/admin/services"),
        read(context, "/api/admin/jellyfin-key"),
        read(context, "/api/admin/metadata"),
        read(context, "/api/admin/server-links"),
        read(context, "/api/admin/jellyfin/setup"),
        read(context, "/api/admin/jellyfin/compat"),
        read(context, "/api/admin/server-update"),
        read(context, "/api/plugins"),
        if with_migration {
            read(context, "/api/admin/database/migration")
        } else {
            Box::pin(async { None })
        },
    ])
    .await;
    let [
        services,
        key,
        metadata,
        links,
        setup,
        compat,
        update,
        plugins,
        migration,
    ] = <[Option<Value>; 9]>::try_from(reads).map_err(|_| Refusal("internal"))?;
    let hints = crate::accounts::account_hints(context).await.ok();
    let services = services.as_ref().and_then(services_attention);
    let links = links
        .and_then(|raw| serde_json::from_value::<ServerLinksReport>(raw).ok())
        .map(|report| evaluate_server_links(&report));
    let setup =
        setup.filter(|s| s.get("checks").is_some_and(Value::is_array) && s.get("error").is_none_or(Value::is_null));
    let installed = compat
        .as_ref()
        .and_then(|c| c.get("installed"))
        .filter(|i| i.is_object());
    let verdict = update.as_ref().and_then(|report| {
        let input = ServerUpdateInput {
            current: text(report, "/current")?,
            latest: text(report, "/latest/version"),
            required_by_clients: text(report, "/requiredByClients"),
            client_minimum: Some(CLIENT_MIN_SERVER.to_owned()),
            channel: text(report, "/install/channel"),
        };
        Some(resolve_server_update(&input))
    });
    let sources = json!({
        "jellyfin": services.as_ref().map(|s| s.0.clone()),
        "adminKey": key.as_ref().map_or(Value::Null, admin_key),
        "databaseDown": services.as_ref().map(|s| s.2),
        "tmdbConfigured": metadata.as_ref().and_then(|m| m.pointer("/tmdb/configured")).cloned(),
        "links": links.as_ref().map(|checks| checks.iter().map(LinkCheckVerdict::as_check).collect::<Vec<_>>()),
        "jellyfinSetup": setup.clone(),
        "jellyfinVersion": installed.and_then(|i| i.get("status")).cloned(),
        "serverUpdate": verdict.as_ref().map(|v| serde_json::to_value(v.status).unwrap_or(Value::Null)),
        "serverUpdateChannel": update.as_ref().and_then(|r| r.pointer("/install/channel")).cloned(),
        "refusedExtensions": plugins.as_ref().map_or(Value::Null, refused_extensions),
        "databaseMigration": migration.as_ref().map(migration_attention),
        "capabilities": context.capabilities.server(),
    });
    let mut sources = sources;
    if !with_migration {
        // Serveur d'avant 1.25 : la source n'existe pas, rien à attendre.
        sources.as_object_mut().map(|fields| fields.remove("databaseMigration"));
    }
    let mut parsed: AttentionSources = serde_json::from_value(sources).map_err(|_| Refusal("internal"))?;
    parsed.dismissed = dismissed(hints.as_ref().map(|h| h.dismissed.as_slice()));
    let update_commands = verdict
        .as_ref()
        .filter(|v| matches!(v.status, ServerUpdateStatus::Advised | ServerUpdateStatus::Mandatory))
        .and_then(|v| {
            let report = update.as_ref()?;
            let install: ServerInstall = serde_json::from_value(report.get("install")?.clone()).ok()?;
            let target = text(report, "/latest/version").or_else(|| v.required.clone());
            build_update_commands(&install, target.as_deref())
        });
    Ok(AdminOverview {
        update_commands,
        attention: build_admin_attention(&parsed),
        jellyfin_url: services.and_then(|s| s.1),
        jellyfin_version: installed.and_then(|i| text(i, "/version")),
        server_current: update.as_ref().and_then(|r| text(r, "/current")),
        server_update: verdict,
        links,
        services_failed: parsed.jellyfin == Some(None),
        server_update_report: update,
        jellyfin_setup: setup,
        database_migration: migration,
    })
}
