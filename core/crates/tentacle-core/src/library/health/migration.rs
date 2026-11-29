//! La MIGRATION de la base du serveur (1.25, MariaDB → SQLite) vue par un
//! client — portage à l'identique de
//! `packages/shared/src/databaseMigration/databaseMigrationView.ts` : ce que
//! `/api/health` (`database`) ou un 503 du mode maintenance disent, en une vue
//! prête à afficher (progression, échec et sa raison, prochain essai).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Les raisons d'un échec — liste FERMÉE ; une raison inconnue vaut `unknown`.
const REASONS: &[&str] = &[
    "source_unreachable",
    "source_config",
    "source_too_old",
    "source_missing",
    "disk_space",
    "unsafe_path",
    "copy_failed",
    "verification_failed",
    "unknown",
];

/// Ce que l'écran d'attente montre.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "DatabaseMigrationView")]
pub enum MigrationView {
    Migrating {
        percent: f64,
        done: f64,
        total: f64,
        eta_seconds: Option<f64>,
    },
    /// `retryInSeconds: null` : pas de nouvel essai automatique (`source_missing`).
    Failed {
        reason: String,
        retry_in_seconds: Option<f64>,
        percent: f64,
    },
}

/// Le relevé de la base quand le serveur répond pendant une migration (ms).
pub const DB_MIGRATION_POLL_MS: u64 = 2_000;

fn number(value: &Value) -> f64 {
    value.as_f64().filter(|number| number.is_finite()).unwrap_or(0.0)
}

/// La vue tirée d'un corps du serveur (`/api/health` ou 503) ; `None` : la base est prête.
pub fn migration_of(body: &Value) -> Option<MigrationView> {
    let database = body.get("database").filter(|value| value.is_object())?;
    let empty = Value::Object(serde_json::Map::new());
    let progress = database
        .get("progress")
        .filter(|value| value.is_object())
        .unwrap_or(&empty);
    let percent = number(&progress["percent"]).floor().clamp(0.0, 100.0);
    match database.get("state").and_then(Value::as_str) {
        Some("migrating") => {
            let eta = &progress["etaSeconds"];
            Some(MigrationView::Migrating {
                percent,
                done: number(&progress["done"]),
                total: number(&progress["total"]),
                eta_seconds: (!eta.is_null()).then(|| number(eta).max(0.0)),
            })
        }
        Some("failed") => {
            let reason = database
                .get("reason")
                .and_then(Value::as_str)
                .filter(|reason| REASONS.contains(reason))
                .unwrap_or("unknown");
            let retry = database
                .get("retryInSeconds")
                .and_then(Value::as_f64)
                .filter(|seconds| seconds.is_finite())
                .map(|seconds| seconds.max(0.0));
            Some(MigrationView::Failed {
                reason: reason.to_owned(),
                retry_in_seconds: retry,
                percent,
            })
        }
        _ => None,
    }
}

/// Un 503 du mode maintenance (`{ state: "migrating" }`).
pub fn is_migration_maintenance(status: u16, body: &Value) -> bool {
    status == 503 && body.get("state").and_then(Value::as_str) == Some("migrating")
}

/// La vue d'un 503 du mode maintenance : son `database`, à défaut sa progression.
pub fn maintenance_view(body: &Value) -> Option<MigrationView> {
    migration_of(body).or_else(|| {
        let progress = body.get("progress").cloned().unwrap_or(Value::Null);
        migration_of(&serde_json::json!({ "database": { "state": "migrating", "progress": progress } }))
    })
}

/// Les mots de l'écran d'attente — portage de `DB_MIGRATION_REASON_KEYS`,
/// `dbMigrationEta` et `dbMigrationRetryClock` : prêts à dire, l'écran n'a qu'à traduire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DatabaseMigrationWords")]
pub struct MigrationWords {
    /// La durée restante : `errors:dbMigrationEtaMinutes` (et `minutes`), `…EtaSoon`, `…EtaUnknown`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub eta_key: crate::wire::FixedStr,
    pub eta_minutes: Option<f64>,
    /// La raison d'un échec, en mots (`errors:dbMigrationReason…`).
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub reason_key: Option<crate::wire::FixedStr>,
    /// Le prochain essai : « dans 1 min 30 s » ; `None` : maintenant, ou aucun essai automatique.
    pub retry_clock: Option<String>,
}

fn reason_key(reason: &str) -> &'static str {
    match reason {
        "source_unreachable" => "errors:dbMigrationReasonUnreachable",
        "source_config" => "errors:dbMigrationReasonConfig",
        "source_too_old" => "errors:dbMigrationReasonTooOld",
        "source_missing" => "errors:dbMigrationReasonMissing",
        "disk_space" => "errors:dbMigrationReasonDiskSpace",
        _ => "errors:dbMigrationReasonOther",
    }
}

/// « 45 s », « 2 min », « 1 min 30 s ».
pub fn retry_clock(seconds: f64) -> String {
    if seconds < 60.0 {
        return format!("{seconds} s");
    }
    let minutes = (seconds / 60.0).floor();
    let rest = seconds % 60.0;
    if rest > 0.0 {
        format!("{minutes} min {rest} s")
    } else {
        format!("{minutes} min")
    }
}

pub fn migration_words(view: &MigrationView) -> MigrationWords {
    match view {
        MigrationView::Migrating { eta_seconds, .. } => {
            let (eta_key, eta_minutes) = match eta_seconds {
                None => ("errors:dbMigrationEtaUnknown", None),
                Some(seconds) if *seconds < 60.0 => ("errors:dbMigrationEtaSoon", None),
                Some(seconds) => ("errors:dbMigrationEtaMinutes", Some((seconds / 60.0).ceil())),
            };
            MigrationWords {
                eta_key,
                eta_minutes,
                reason_key: None,
                retry_clock: None,
            }
        }
        MigrationView::Failed {
            reason,
            retry_in_seconds,
            ..
        } => MigrationWords {
            eta_key: "errors:dbMigrationEtaUnknown",
            eta_minutes: None,
            reason_key: Some(reason_key(reason)),
            retry_clock: retry_in_seconds.filter(|seconds| *seconds > 0.0).map(retry_clock),
        },
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn progress_is_bounded_and_an_unknown_reason_is_unknown() {
        let body = json!({ "database": { "state": "migrating", "progress": { "percent": 140.7, "done": 3, "total": 9, "etaSeconds": -4 } } });
        assert_eq!(
            migration_of(&body),
            Some(MigrationView::Migrating {
                percent: 100.0,
                done: 3.0,
                total: 9.0,
                eta_seconds: Some(0.0)
            })
        );
        let failed = json!({ "database": { "state": "failed", "reason": "planète", "retryInSeconds": 30 } });
        assert_eq!(
            migration_of(&failed),
            Some(MigrationView::Failed {
                reason: "unknown".to_owned(),
                retry_in_seconds: Some(30.0),
                percent: 0.0
            })
        );
        assert_eq!(migration_of(&json!({ "database": { "state": "ready" } })), None);
        assert_eq!(migration_of(&json!({ "ok": true })), None);
    }

    #[test]
    fn a_maintenance_503_without_database_still_says_migrating() {
        let body = json!({ "state": "migrating", "progress": { "percent": 12 } });
        assert!(is_migration_maintenance(503, &body));
        assert!(!is_migration_maintenance(500, &body));
        let view = maintenance_view(&body).expect("une migration");
        assert!(matches!(view, MigrationView::Migrating { percent, eta_seconds: None, .. } if percent == 12.0));
    }
}

#[cfg(test)]
mod parity_tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    struct Input {
        status: u16,
        body: Value,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("library/database-migration.cases.json");
        assert!(cases.len() >= 12, "le jeu de cas communs est trop mince");
        for case in cases {
            let got = json!({
                "view": migration_of(&case.input.body),
                "maintenance": is_migration_maintenance(case.input.status, &case.input.body),
            });
            parity::assert_same_json(&got, &case.expected, &case.name);
        }
    }
}
