//! L'ACTIVITÉ de la vue d'ensemble — portage d'`apps/web/src/components/
//! admin/home/overviewSummary.ts` (gelé : parité par la transcription de ses
//! tests, `activity_tests.rs`) : la santé de Jellyfin et de la base, puis les
//! tuiles (sessions, tickets, extensions, comptes, invitations, garder hors
//! ligne). Chaque lecteur accepte n'importe quoi et rend `None` quand la forme
//! n'est pas la bonne : le bureau parle à des serveurs de toutes versions.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::text::js_trim;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminServiceHealth {
    /// `connected`, `error`, `not_configured`, `unknown`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub state: crate::wire::FixedStr,
    pub version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminServicesHealth {
    pub jellyfin: AdminServiceHealth,
    pub database: AdminServiceHealth,
}

fn health_state(raw: Option<&Value>) -> &'static str {
    match raw.and_then(Value::as_str) {
        Some("connected") => "connected",
        Some("error") => "error",
        Some("disconnected" | "not_configured") => "not_configured",
        _ => "unknown",
    }
}

fn short_version(raw: Option<&Value>) -> Option<String> {
    let text = js_trim(raw?.as_str()?);
    (!text.is_empty()).then(|| text.split('-').next().unwrap_or("").to_owned())
}

/// « SQLite 3.46.0 », « MariaDB 11.4.4 », « MySQL 8.0.36 » (`formatDatabaseVersion`).
pub fn format_database_version(raw: &str, engine: Option<&str>) -> String {
    if let Some(engine) = engine {
        let name = if engine.to_lowercase() == "sqlite" {
            "SQLite"
        } else {
            engine
        };
        return if raw.is_empty() {
            String::new()
        } else {
            format!("{name} {raw}")
        };
    }
    // `^\d+(?:\.\d+){0,2}`
    let mut end = raw.bytes().take_while(u8::is_ascii_digit).count();
    if end == 0 {
        return raw.to_owned();
    }
    for _ in 0..2 {
        let rest = &raw.as_bytes()[end..];
        let digits = rest.iter().skip(1).take_while(|b| b.is_ascii_digit()).count();
        if rest.first() != Some(&b'.') || digits == 0 {
            break;
        }
        end += 1 + digits;
    }
    let numbers = &raw[..end];
    let brand = if raw.to_lowercase().contains("mariadb") {
        "MariaDB"
    } else {
        "MySQL"
    };
    format!("{brand} {numbers}")
}

pub fn read_services_health(raw: &Value) -> Option<AdminServicesHealth> {
    let jellyfin = raw.get("jellyfin").filter(|v| v.is_object())?;
    let database = raw.get("database").filter(|v| v.is_object())?;
    let db_version = database
        .get("version")
        .and_then(Value::as_str)
        .map(js_trim)
        .filter(|v| !v.is_empty())
        .map(|v| format_database_version(v, database.get("engine").and_then(Value::as_str)))
        .filter(|v| !v.is_empty());
    Some(AdminServicesHealth {
        jellyfin: AdminServiceHealth {
            state: health_state(jellyfin.get("status")),
            version: short_version(jellyfin.get("version")),
        },
        database: AdminServiceHealth {
            state: health_state(database.get("status")),
            version: db_version,
        },
    })
}

fn objects(raw: &Value) -> Option<Vec<&Value>> {
    Some(raw.as_array()?.iter().filter(|v| v.is_object()).collect())
}

fn is_true(value: &Value, key: &str) -> bool {
    value.get(key) == Some(&Value::Bool(true))
}

fn number(value: &Value, key: &str) -> f64 {
    value
        .get(key)
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
        .unwrap_or(0.0)
}

macro_rules! summary {
    ($name:ident { $($field:ident: $ty:ty),* }) => {
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
        #[serde(rename_all = "camelCase")]
        #[ts(export)]
        pub struct $name { $(pub $field: $ty),* }
    };
}

summary!(AdminAccountsSummary {
    total: u32,
    admins: u32,
    disabled: u32
});
summary!(AdminInvitesSummary {
    active: u32,
    seats_left: f64
});
summary!(AdminPluginsSummary { installed: u32, updates: Option<u32>, restart_required: u32 });
summary!(AdminSessionsSummary {
    playing: u32,
    paused: u32,
    groups: u32
});
summary!(AdminDownloadsSummary {
    allowed: u32,
    total: u32
});

fn count_true(values: &[&Value], key: &str) -> u32 {
    values.iter().filter(|v| is_true(v, key)).count() as u32
}

/// Comptes : tous, administrateurs, désactivés.
pub fn summarize_accounts(raw: &Value) -> Option<AdminAccountsSummary> {
    let users = objects(raw)?;
    Some(AdminAccountsSummary {
        total: users.len() as u32,
        admins: count_true(&users, "isAdministrator"),
        disabled: count_true(&users, "isDisabled"),
    })
}

/// Invitations : actives (places restantes, pas expirées), et places restantes.
pub fn summarize_invites(raw: &Value, now_ms: i64) -> Option<AdminInvitesSummary> {
    let (mut active, mut seats_left) = (0, 0.0);
    for invite in raw.as_array()?.iter().filter(|v| v.is_object()) {
        let left = number(invite, "maxUses") - number(invite, "currentUses");
        let expires = invite
            .get("expiresAt")
            .and_then(Value::as_str)
            .and_then(crate::family::iso_date::js_date_parse);
        if left > 0.0 && !expires.is_some_and(|at| at < now_ms) {
            active += 1;
            seats_left += left;
        }
    }
    Some(AdminInvitesSummary { active, seats_left })
}

/// Extensions : installées, mises à jour (`null` sans catalogue), redémarrage requis.
pub fn summarize_plugins(installed: &Value, marketplace: Option<&Value>) -> Option<AdminPluginsSummary> {
    let plugins = objects(installed)?;
    let updates = marketplace.and_then(Value::as_array).map(|entries| {
        entries
            .iter()
            .filter(|e| e.is_object() && is_true(e, "installed") && is_true(e, "updateAvailable"))
            .count() as u32
    });
    Some(AdminPluginsSummary {
        installed: plugins.len() as u32,
        updates,
        restart_required: count_true(&plugins, "restartRequired"),
    })
}

/// Sessions : en lecture, en pause, salles de Watch Together.
pub fn summarize_sessions(raw: &Value) -> Option<AdminSessionsSummary> {
    let sessions = raw.get("sessions")?.as_array()?;
    let playing: Vec<&Value> = sessions
        .iter()
        .filter(|s| s.is_object() && s.get("nowPlaying").is_some_and(|n| !n.is_null()))
        .collect();
    let groups = raw.get("groups").and_then(Value::as_array).map_or(0, Vec::len) as u32;
    Some(AdminSessionsSummary {
        playing: playing.len() as u32,
        paused: count_true(&playing, "isPaused"),
        groups,
    })
}

/// Garder hors ligne : comptes autorisés, sur tous.
pub fn summarize_downloads(raw: &Value) -> Option<AdminDownloadsSummary> {
    let users = objects(raw)?;
    Some(AdminDownloadsSummary {
        allowed: count_true(&users, "enableContentDownloading"),
        total: users.len() as u32,
    })
}

pub fn ticket_total(raw: &Value) -> Option<f64> {
    raw.get("total")?.as_f64()
}

/// Les tuiles de la vue d'ensemble, lues d'un coup ; une lecture ratée vaut `null`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminActivity {
    pub health: Option<AdminServicesHealth>,
    pub sessions: Option<AdminSessionsSummary>,
    /// Tickets ouverts, et en cours.
    pub tickets_open: Option<f64>,
    pub tickets_in_progress: Option<f64>,
    pub plugins: Option<AdminPluginsSummary>,
    pub accounts: Option<AdminAccountsSummary>,
    pub invites: Option<AdminInvitesSummary>,
    pub downloads: Option<AdminDownloadsSummary>,
}

pub async fn admin_activity(context: &crate::context::CoreContext) -> Result<AdminActivity, crate::door::Refusal> {
    use std::future::Future;
    use std::pin::Pin;
    let server = context.tentacle()?;
    let read = |path: &'static str| -> Pin<Box<dyn Future<Output = Option<Value>> + '_>> {
        let server = server.clone();
        Box::pin(async move { server.get::<Value>(path).await.ok() })
    };
    let reads = crate::library::remote::fetch::join_all(vec![
        read("/api/admin/services"),
        read("/api/admin/sessions"),
        read("/api/tickets/all?page=1&limit=1&status=open"),
        read("/api/tickets/all?page=1&limit=1&status=in_progress"),
        read("/api/plugins"),
        read("/api/plugins/marketplace"),
        read("/api/admin/users"),
        read("/api/invites"),
        read("/api/admin/downloads/users"),
    ])
    .await;
    let at = |index: usize| reads.get(index).cloned().flatten();
    let open = at(2);
    Ok(AdminActivity {
        health: at(0).as_ref().and_then(read_services_health),
        sessions: at(1).as_ref().and_then(summarize_sessions),
        tickets_in_progress: open
            .as_ref()
            .map(|_| at(3).as_ref().and_then(ticket_total).unwrap_or(0.0)),
        tickets_open: open.as_ref().and_then(ticket_total),
        plugins: at(4)
            .as_ref()
            .and_then(|installed| summarize_plugins(installed, at(5).as_ref())),
        accounts: at(6).as_ref().and_then(summarize_accounts),
        invites: at(7).as_ref().and_then(|raw| summarize_invites(raw, context.now_ms())),
        downloads: at(8).as_ref().and_then(summarize_downloads),
    })
}
