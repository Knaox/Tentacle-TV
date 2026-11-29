//! ADMIN › JELLYFIN, le haut de la page (`ServicesSummary.tsx`, `serviceSummary.ts`,
//! `JellyfinSection.tsx`) : les quatre cartes d'état (Jellyfin, base de données, adresse
//! publique, lecture directe), et la connexion à Jellyfin telle que le serveur la constate,
//! avec ce que Jellyfin pense de la clé. Lectures : `/api/admin/services`, `…/public-url`,
//! `…/direct-streaming`, `…/jellyfin-key` (`?refresh=1` : « Revérifier » refait le verdict).

use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::call::{CallMethod, admin_call};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::remote::fetch::join_all;

pub use super::urls::{host_of, is_http_url};

/// L'état d'un service en une ligne : un ton, une clé de l'espace `adminServices`, un détail.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminServiceTile")]
pub struct ServiceTile {
    /// `jellyfin`, `database`, `publicurl`, `directstreaming` (l'ancre de sa section).
    pub id: String,
    /// `success`, `warning`, `error`, `neutral`.
    pub tone: String,
    /// La clé de l'état (`summaryUnknown` quand la lecture a échoué).
    pub label: String,
    /// Le détail brut (version, hôte), affiché tel quel.
    pub detail: Option<String>,
    /// Le détail à traduire, quand il n'y a rien de brut.
    pub detail_key: Option<String>,
}

/// La connexion à Jellyfin, pour son formulaire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminJellyfinConnection")]
pub struct JellyfinConnection {
    pub url: String,
    pub server_name: Option<String>,
    pub version: Option<String>,
    /// `null` : serveur d'avant la règle « vide = garder la clé » (le champ l'exige alors).
    pub api_key_configured: Option<bool>,
    /// La pastille de la section (même règle que la carte).
    pub summary: ServiceTile,
    /// Ce que Jellyfin pense de la clé : (`success` | `warning` | `error`, clé `keyHealth…`).
    pub key_health: Option<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminServicesPage")]
pub struct ServicesPage {
    pub tiles: Vec<ServiceTile>,
    /// `null` : `/api/admin/services` n'a pas répondu.
    pub jellyfin: Option<JellyfinConnection>,
    /// Le serveur déclare `admin.segmentPlugins` : « Installer / réparer » les greffons de passages
    /// (sans elle, la phrase d'avant). Posé par la lecture, d'après les capacités de la session.
    #[serde(default)]
    pub segment_plugins: bool,
}

fn s(v: &Value, pointer: &str) -> String {
    v.pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned()
}

fn opt(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

fn tile(id: &str, tone: &str, label: &str, detail: Option<String>) -> ServiceTile {
    ServiceTile {
        id: id.into(),
        tone: tone.into(),
        label: label.into(),
        detail,
        detail_key: None,
    }
}

/// « 3.46.0 » de SQLite → « SQLite 3.46.0 » ; sans moteur (MariaDB d'avant 1.25) : « MariaDB 11.4.4 ».
pub fn format_database_version(raw: &str, engine: Option<&str>) -> String {
    if let Some(engine) = engine {
        let name = if engine.eq_ignore_ascii_case("sqlite") {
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
    let numbers: String = {
        let mut parts = Vec::new();
        for part in raw.split('.').take(3) {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            if digits.is_empty() {
                break;
            }
            let whole = digits.len() == part.len();
            parts.push(digits);
            if !whole {
                break;
            }
        }
        parts.join(".")
    };
    if numbers.is_empty() {
        return raw.to_owned();
    }
    let maria = raw.to_ascii_lowercase().contains("mariadb");
    format!("{} {numbers}", if maria { "MariaDB" } else { "MySQL" })
}

/// `summarizeJellyfin` — `key` : l'état français du contrat (`ok`, `revoquee`, `sansDroits`…).
pub fn summarize_jellyfin(jellyfin: &Value, key: Option<&str>) -> ServiceTile {
    let version = opt(s(jellyfin, "/version")).map(|v| format!("Jellyfin {v}"));
    let host = opt(host_of(&s(jellyfin, "/url")));
    match s(jellyfin, "/status").as_str() {
        "connected" if matches!(key, Some("revoquee" | "sansDroits")) => {
            tile("jellyfin", "warning", "jellyfinKeyToReview", version)
        }
        "connected" => tile("jellyfin", "success", "jellyfinConnected", version),
        "error" => match s(jellyfin, "/error").as_str() {
            "jellyfin-rejected" => {
                let status = jellyfin
                    .get("httpStatus")
                    .and_then(Value::as_i64)
                    .map(|code| format!("HTTP {code}"));
                tile("jellyfin", "error", "jellyfinRejected", status)
            }
            "jellyfin-invalid" => tile("jellyfin", "error", "jellyfinNotJellyfin", host),
            _ => tile("jellyfin", "error", "jellyfinUnreachable", host),
        },
        _ => tile("jellyfin", "warning", "jellyfinNotConfigured", None),
    }
}

/// `summarizeDatabase`.
pub fn summarize_database(database: &Value) -> ServiceTile {
    let engine = opt(s(database, "/engine"));
    let version = opt(format_database_version(&s(database, "/version"), engine.as_deref()));
    match s(database, "/status").as_str() {
        "connected" if engine.is_none() && database.get("pendingRestart") == Some(&Value::Bool(true)) => {
            tile("database", "warning", "databaseRestart", version)
        }
        "connected" if s(database, "/storage") == "network" => {
            tile("database", "warning", "databaseOnNetwork", version)
        }
        "connected" => tile("database", "success", "databaseConnected", version),
        "error" if engine.is_none() => tile("database", "error", "databaseDown", opt(s(database, "/fields/host"))),
        "error" => tile("database", "error", "databaseWontOpen", None),
        _ => tile("database", "error", "databaseNotConfigured", None),
    }
}

/// `summarizePublicUrl` (l'adresse effective : réglée, sinon celle de l'environnement).
pub fn summarize_public_url(config: &Value) -> ServiceTile {
    let effective = [
        s(config, "/effectiveUrl"),
        s(config, "/publicUrl"),
        s(config, "/envFallback"),
    ]
    .into_iter()
    .find(|u| !u.is_empty());
    match effective {
        Some(url) => tile("publicurl", "success", "publicUrlSet", Some(host_of(&url))),
        None => ServiceTile {
            detail_key: Some("publicUrlPairingBlocked".into()),
            ..tile("publicurl", "warning", "publicUrlMissing", None)
        },
    }
}

/// `summarizeDirectStreaming`.
pub fn summarize_direct(config: &Value) -> ServiceTile {
    if config.get("enabled") == Some(&Value::Bool(true)) {
        let host = opt(host_of(&s(config, "/publicUrl"))).or_else(|| opt(host_of(&s(config, "/privateUrl"))));
        tile("directstreaming", "success", "directOn", host)
    } else {
        tile("directstreaming", "neutral", "directOff", None)
    }
}

fn key_health(key: Option<&str>) -> Option<(String, String)> {
    let (tone, label) = match key? {
        "ok" => ("success", "keyHealthOk"),
        "revoquee" => ("error", "keyHealthRevoked"),
        "sansDroits" => ("warning", "keyHealthNoRights"),
        "absente" => ("warning", "keyHealthMissing"),
        // « Injoignable » ne dit rien de la clé : Jellyfin était seulement muet.
        _ => return None,
    };
    Some((tone.into(), label.into()))
}

/// La page, d'après les quatre lectures (`None` : la lecture a échoué). Règle PURE.
pub fn services_page(
    status: Option<&Value>,
    public_url: Option<&Value>,
    direct: Option<&Value>,
    key: Option<&str>,
) -> ServicesPage {
    let unknown = |id: &str| tile(id, "error", "summaryUnknown", None);
    let jellyfin_tile = status.map_or_else(|| unknown("jellyfin"), |st| summarize_jellyfin(&st["jellyfin"], key));
    let tiles = vec![
        jellyfin_tile.clone(),
        status.map_or_else(|| unknown("database"), |st| summarize_database(&st["database"])),
        public_url.map_or_else(|| unknown("publicurl"), summarize_public_url),
        direct.map_or_else(|| unknown("directstreaming"), summarize_direct),
    ];
    let jellyfin = status.map(|st| {
        let jf = &st["jellyfin"];
        JellyfinConnection {
            url: s(jf, "/url"),
            server_name: opt(s(jf, "/serverName")),
            version: opt(s(jf, "/version")),
            api_key_configured: jf.get("apiKeyConfigured").and_then(Value::as_bool),
            summary: jellyfin_tile,
            key_health: key_health(key),
        }
    });
    ServicesPage {
        tiles,
        jellyfin,
        segment_plugins: false,
    }
}

/// `admin.servicesPage` — les quatre lectures en même temps.
pub async fn read_services_page(context: &CoreContext, refresh: bool) -> Result<ServicesPage, Refusal> {
    let key_path = if refresh {
        "/api/admin/jellyfin-key?refresh=1"
    } else {
        "/api/admin/jellyfin-key"
    };
    context.tentacle()?;
    let paths = [
        "/api/admin/services",
        "/api/admin/public-url",
        "/api/admin/direct-streaming",
        key_path,
    ];
    let reads: Vec<Pin<Box<dyn Future<Output = Option<Value>> + '_>>> = paths
        .into_iter()
        .map(|path| Box::pin(async move { admin_call(context, CallMethod::Get, path, None).await.ok() }) as _)
        .collect();
    let [status, public_url, direct, key]: [Option<Value>; 4] =
        join_all(reads).await.try_into().map_err(|_| Refusal("load_failed"))?;
    let key = key.as_ref().and_then(|k| k.get("etat")).and_then(Value::as_str);
    let mut page = services_page(status.as_ref(), public_url.as_ref(), direct.as_ref(), key);
    page.segment_plugins = context.capabilities.server_has("admin.segmentPlugins");
    Ok(page)
}
