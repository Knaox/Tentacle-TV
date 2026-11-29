//! ADMIN › SYSTÈME — la base de données venue de MariaDB (`MigrationPanel.tsx`,
//! `RemovalGuide.tsx`, `OfficialStackGuide.tsx`) et la zone de danger
//! (`DangerZoneSection.tsx`), gelés : règles transcrites ici.
//!
//! - la migration (`GET /api/admin/database/migration`, serveur qui déclare
//!   `server.databaseMigration`) : ce qui a été copié, le cache en cours,
//!   « Migrer à nouveau » quand l'ancienne base a changé ou n'a jamais migré ;
//! - le guide de retrait : les installations dans l'ordre de ce que le serveur
//!   a détecté, les commandes du SERVEUR (jamais construites ici, sauf celle
//!   qui télécharge la pile d'aujourd'hui, `currentStacks.ts`) ;
//! - la réinitialisation : seulement après le mot de confirmation TAPÉ.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::call::{CallMethod, admin_call};
use crate::context::CoreContext;
use crate::door::Refusal;

pub const CURRENT_STACKS: [&str; 2] = ["tentacle-full", "tentacle-only"];

/// Les onglets du guide, dans l'ordre de ce que le serveur a détecté.
pub fn removal_tabs(kind: &str) -> [&'static str; 7] {
    match kind {
        "official-stack" => [
            "officialStack",
            "compose",
            "portainer",
            "synology",
            "unraid",
            "casaos",
            "external",
        ],
        "compose-service" => [
            "compose",
            "portainer",
            "synology",
            "unraid",
            "casaos",
            "officialStack",
            "external",
        ],
        "external" => [
            "external",
            "compose",
            "portainer",
            "synology",
            "unraid",
            "casaos",
            "officialStack",
        ],
        _ => [
            "compose",
            "portainer",
            "synology",
            "unraid",
            "casaos",
            "officialStack",
            "external",
        ],
    }
}

/// La commande à copier dans le dossier de la pile : elle REMPLACE son `compose.yaml`.
pub fn stack_download_command(stack: &str) -> String {
    format!(
        "curl -fsSLo compose.yaml https://raw.githubusercontent.com/Knaox/Tentacle-TV/main/stacks/{stack}/compose.yaml"
    )
}

/// Le mot tapé est-il celui qu'on attend (casse, accents et espaces autour ignorés) ?
pub fn matches_confirmation(input: &str, expected: &str) -> bool {
    let fold = |value: &str| -> String {
        value
            .trim()
            .to_lowercase()
            .chars()
            .map(|c| match c {
                'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
                'ç' => 'c',
                'è' | 'é' | 'ê' | 'ë' => 'e',
                'ì' | 'í' | 'î' | 'ï' => 'i',
                'ñ' => 'n',
                'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
                'ù' | 'ú' | 'û' | 'ü' => 'u',
                'ý' | 'ÿ' => 'y',
                other => other,
            })
            .collect()
    };
    let expected = fold(expected);
    !expected.is_empty() && fold(input) == expected
}

/// Une commande à copier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCopyCommand")]
pub struct CopyCommand {
    pub label: String,
    pub code: String,
}

/// La carte de la migration, prête à dire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminMigrationCard")]
pub struct MigrationView {
    /// Le rapport de copie tel que le serveur le donne (`finishedAt`, `tables`, `rows`…).
    #[ts(type = "Record<string, unknown> | null")]
    pub report: Option<Value>,
    /// La copie du cache est en cours : sa part faite (0-100).
    pub cache_percent: Option<f64>,
    /// `unrecognized` / `retired` / `refused` → les tables, si la liste n'est pas vide.
    pub lists: Vec<(String, Vec<String>)>,
    pub offer_remigrate: bool,
    /// MariaDB n'est plus nécessaire : le guide de retrait.
    pub removal_ready: bool,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub tabs: Vec<&'static str>,
    pub service: String,
    pub containerized: bool,
    pub forget_command: Option<String>,
    pub drop_command: Option<String>,
    /// Les piles d'aujourd'hui à télécharger (celle que le serveur nomme, sinon les deux).
    pub stack_commands: Vec<CopyCommand>,
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|v| v.as_str().or_else(|| v.get("table").and_then(Value::as_str)))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Lit le résumé du serveur ; `None` : rien à montrer (pas de MariaDB, ou illisible).
pub fn migration_view(raw: &Value) -> Option<MigrationView> {
    let legacy = raw.get("legacy").and_then(Value::as_str)?;
    if !matches!(legacy, "none" | "pending" | "migrated" | "never_migrated") {
        return None;
    }
    let removal = raw.get("removal")?;
    let cache = raw.get("cache")?;
    let report = raw.get("report").filter(|r| !r.is_null()).cloned();
    if legacy == "none" && report.is_none() {
        return None;
    }
    let lists = report
        .as_ref()
        .map(|r| {
            ["unrecognized", "retired", "refused"]
                .into_iter()
                .map(|key| (key.to_owned(), strings(r.get(key))))
                .filter(|(_, names)| !names.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let changed = raw.pointer("/sourceCheck/status").and_then(Value::as_str) == Some("changed");
    let configured = raw.get("sourceConfigured").and_then(Value::as_bool).unwrap_or(false);
    let text = |key: &str| {
        removal
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let new_stack = text("newStack").filter(|s| CURRENT_STACKS.contains(&s.as_str()));
    let stacks: Vec<&str> = match &new_stack {
        Some(stack) => vec![stack.as_str()],
        None => CURRENT_STACKS.to_vec(),
    };
    let running = cache.get("phase").and_then(Value::as_str) == Some("running");
    Some(MigrationView {
        cache_percent: running.then(|| cache.get("percent").and_then(Value::as_f64).unwrap_or(0.0)),
        lists,
        offer_remigrate: configured && (changed || legacy == "never_migrated"),
        removal_ready: legacy == "migrated" && !running,
        tabs: removal_tabs(removal.get("kind").and_then(Value::as_str).unwrap_or("unknown")).to_vec(),
        service: text("dbService").unwrap_or_else(|| "db".to_owned()),
        containerized: removal.get("containerized").and_then(Value::as_bool).unwrap_or(false),
        forget_command: text("forgetCommand"),
        drop_command: text("dropCommand"),
        stack_commands: stacks
            .into_iter()
            .map(|stack| CopyCommand {
                label: stack.to_owned(),
                code: stack_download_command(stack),
            })
            .collect(),
        report,
    })
}

/// `admin.databaseMigration` — `None` face à un serveur qui ne la déclare pas.
pub async fn read_migration(context: &CoreContext) -> Result<Option<MigrationView>, Refusal> {
    if !context.capabilities.server_has("server.databaseMigration") {
        return Ok(None);
    }
    let raw = admin_call(context, CallMethod::Get, "/api/admin/database/migration", None).await?;
    Ok(migration_view(&raw))
}

/// `admin.resetServer` — refusé (`reset_unconfirmed`) sans le mot tapé.
pub async fn reset_server(context: &CoreContext, typed: &str, expected: &str) -> Result<(), Refusal> {
    if !matches_confirmation(typed, expected) {
        return Err(Refusal("reset_unconfirmed"));
    }
    admin_call(
        context,
        CallMethod::Post,
        "/api/admin/reset-server",
        Some(&Value::Object(Default::default())),
    )
    .await
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn le_mot_de_confirmation() {
        assert!(matches_confirmation(" Réinitialiser ", "réinitialiser"));
        assert!(matches_confirmation("REINITIALISER", "réinitialiser"));
        assert!(!matches_confirmation("réinit", "réinitialiser"));
        assert!(!matches_confirmation("", ""));
    }

    #[test]
    fn la_migration_et_son_guide() {
        let raw = json!({
            "legacy": "migrated", "sourceConfigured": true,
            "report": { "finishedAt": 1, "tables": 3, "rows": 10, "unrecognized": ["x"], "retired": [], "refused": [{ "table": "y", "reason": "z" }] },
            "cache": { "phase": "done", "percent": 100 },
            "sourceCheck": { "status": "changed", "why": "data" },
            "removal": { "kind": "external", "dbService": null, "containerized": true, "dropCommand": "DROP DATABASE t;", "newStack": "tentacle-only" }
        });
        let view = migration_view(&raw).unwrap();
        assert_eq!(view.tabs[0], "external");
        assert!(view.offer_remigrate && view.removal_ready);
        assert_eq!(view.service, "db");
        assert_eq!(
            view.lists,
            [
                ("unrecognized".into(), vec!["x".into()]),
                ("refused".into(), vec!["y".into()])
            ]
        );
        assert_eq!(view.stack_commands.len(), 1);
        assert!(
            view.stack_commands[0]
                .code
                .ends_with("stacks/tentacle-only/compose.yaml")
        );
        assert!(migration_view(&json!({ "legacy": "none", "report": null, "cache": {}, "removal": {} })).is_none());
        assert_eq!(removal_tabs("bizarre")[0], "compose");
    }
}
