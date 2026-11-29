//! Le rapport des réglages de Jellyfin (`/api/admin/jellyfin/setup`, contrat GELÉ
//! `packages/shared/src/jellyfinCompat/setupContract.ts`) tel que la page le lit, et ce que la liste
//! en dit (`setupPresentation.ts`) : le ton d'un état, l'avancement, les gestes qui se confirment,
//! le mot de chaque geste, la clé d'un échec.
use serde::Deserialize;

use crate::kit::Tone;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Report {
    pub jellyfin_version: Option<String>,
    pub dashboard_url: Option<String>,
    pub restart_pending: bool,
    /// `not-configured`, `unreachable`, `rejected`… : le rapport n'a pas pu se faire.
    pub error: Option<String>,
    pub checks: Vec<Check>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Check {
    pub id: String,
    /// `essential`, `recommended`, `optional`.
    pub level: String,
    /// `done`, `todo`, `pending-restart`, `not-needed`, `unknown`.
    pub state: String,
    pub libraries: Option<Vec<Library>>,
    pub current: Option<String>,
    pub missing_tmdb: Option<i64>,
    pub plugins: Option<Vec<Plugin>>,
    pub task: Option<Task>,
    pub trailers: Option<Trailers>,
    pub action: Option<String>,
    pub dashboard_path: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Library {
    pub name: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Plugin {
    pub name: String,
    /// `active`, `restart`, `disabled`, `missing`.
    pub state: String,
    pub official: bool,
    pub homepage: Option<String>,
    pub repository_url: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Task {
    /// `idle`, `running`.
    pub state: String,
    pub progress: Option<f64>,
    pub last_run_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Trailers {
    pub titles: u64,
    pub with_tmdb: u64,
    pub with_trailer: u64,
    pub sampled: bool,
    pub tmdb_blocked: bool,
    pub jellyseerr: bool,
    pub refreshing: bool,
    pub compat_gaps: Vec<Gap>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Gap {
    pub label: Localized,
    pub note: Option<Localized>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Localized {
    pub fr: String,
    pub en: String,
}

impl Localized {
    pub fn pick(&self, french: bool) -> &str {
        if french { &self.fr } else { &self.en }
    }
}

/// Le ton suit l'état ET l'importance : un réglage facultatif à faire ne crie pas.
pub fn state_tone(check: &Check) -> Tone {
    match (check.state.as_str(), check.level.as_str()) {
        ("done", _) => Tone::Success,
        ("pending-restart", _) => Tone::Warning,
        ("todo", "essential") => Tone::Error,
        ("todo", "recommended") => Tone::Warning,
        ("todo", _) => Tone::Info,
        _ => Tone::Neutral,
    }
}

pub fn state_label(state: &str) -> &'static str {
    match state {
        "done" => "stateDone",
        "todo" => "stateTodo",
        "pending-restart" => "statePendingRestart",
        "not-needed" => "stateNotNeeded",
        _ => "stateUnknown",
    }
}

pub fn level_label(level: &str) -> &'static str {
    match level {
        "essential" => "levelEssential",
        "recommended" => "levelRecommended",
        _ => "levelOptional",
    }
}

/// Ce qui est en place (fait, inutile ici) attend « Voir les N réglages déjà en place ».
pub fn settled(check: &Check) -> bool {
    matches!(check.state.as_str(), "done" | "not-needed")
}

/// L'avancement : les réglages qui se font, et ceux qui sont faits (un redémarrage attendu n'est
/// pas encore fait).
pub fn progress(checks: &[Check]) -> (usize, usize) {
    let counted = checks
        .iter()
        .filter(|check| matches!(check.state.as_str(), "done" | "todo" | "pending-restart"));
    let total = counted.clone().count();
    (counted.filter(|check| check.state == "done").count(), total)
}

/// Les bibliothèques d'un réglage par bibliothèque : activées, puis à activer.
pub fn split_libraries(check: &Check) -> (Vec<String>, Vec<String>) {
    let libraries = check.libraries.as_deref().unwrap_or_default();
    let names = |on: bool| {
        libraries
            .iter()
            .filter(|library| library.enabled == on)
            .map(|library| library.name.clone())
            .collect()
    };
    (names(true), names(false))
}

/// Les gestes qui RÈGLENT quelque chose ; les autres (générer, relancer) prolongent un réglage fait.
pub fn fixes(action: &str) -> bool {
    matches!(
        action,
        "enableTrickplay"
            | "enableRealtimeMonitor"
            | "setMetadataLanguage"
            | "installChapterSegments"
            | "refreshMissingMetadata"
            | "enableHevcEncoding"
            | "shortenLibraryUpdateDelay"
    )
}

/// Les gestes lourds se confirment : titre, texte, bouton.
pub fn confirm_copy(action: &str) -> Option<[&'static str; 3]> {
    Some(match action {
        "installChapterSegments" => ["installConfirmTitle", "installConfirmBody", "installConfirm"],
        "generateTrickplay" => ["generateConfirmTitle", "generateConfirmBody", "generateConfirm"],
        "scanMediaSegments" => ["rescanConfirmTitle", "rescanConfirmBody", "rescanConfirm"],
        "refreshMissingMetadata" => ["refreshConfirmTitle", "refreshConfirmBody", "refreshConfirm"],
        _ => return None,
    })
}

/// La clé de l'échec d'un geste, d'après le code que renvoie le serveur.
pub fn apply_error_key(code: Option<&str>) -> String {
    match code {
        Some(code @ ("busy" | "not-applied" | "unreachable" | "rejected" | "not-configured")) => {
            format!("applyError_{code}")
        }
        _ => "applyError_generic".to_owned(),
    }
}

/// La langue proposée pour les métadonnées : celle de l'interface, son pays par défaut.
pub fn language_choice(french: bool) -> (&'static str, &'static str, &'static str) {
    if french {
        ("fr", "FR", "français (France)")
    } else {
        ("en", "US", "American English")
    }
}

/// Une tâche ou une actualisation en cours : la liste se relit jusqu'au bout.
pub fn needs_follow(report: &Report) -> bool {
    report.checks.iter().any(|check| {
        check.task.as_ref().is_some_and(|task| task.state == "running")
            || check.trailers.as_ref().is_some_and(|trailers| trailers.refreshing)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(state: &str, level: &str) -> Check {
        Check {
            state: state.into(),
            level: level.into(),
            ..Check::default()
        }
    }

    #[test]
    fn the_tone_follows_the_state_and_the_level() {
        assert!(state_tone(&check("todo", "essential")) == Tone::Error);
        assert!(state_tone(&check("todo", "recommended")) == Tone::Warning);
        assert!(state_tone(&check("todo", "optional")) == Tone::Info);
        assert!(state_tone(&check("done", "optional")) == Tone::Success);
        assert!(state_tone(&check("unknown", "essential")) == Tone::Neutral);
    }

    #[test]
    fn progress_counts_neither_the_needless_nor_the_unknown() {
        let checks = [
            check("done", "essential"),
            check("todo", "recommended"),
            check("pending-restart", "optional"),
            check("not-needed", "optional"),
            check("unknown", "optional"),
        ];
        assert_eq!(progress(&checks), (1, 3));
    }

    #[test]
    fn an_unknown_code_is_a_generic_failure() {
        assert_eq!(apply_error_key(Some("busy")), "applyError_busy");
        assert_eq!(apply_error_key(Some("teapot")), "applyError_generic");
        assert_eq!(apply_error_key(None), "applyError_generic");
    }

    #[test]
    fn the_server_report_reads_as_is() {
        let raw = r#"{"checkedAt":"x","jellyfinVersion":"10.11.6","dashboardUrl":null,"restartPending":false,
            "error":null,"checks":[{"id":"trickplay","level":"recommended","state":"todo",
            "libraries":[{"id":"a","name":"Films","enabled":true},{"id":"b","name":"Séries","enabled":false}],
            "current":null,"missingTmdb":null,"plugins":null,
            "task":{"state":"running","progress":42,"lastRunAt":null,"lastStatus":null},
            "trailers":null,"action":"enableTrickplay","dashboardPath":"/web/#/x"}]}"#;
        let report: Report = serde_json::from_str(raw).expect("rapport");
        assert_eq!(
            split_libraries(&report.checks[0]),
            (vec!["Films".into()], vec!["Séries".into()])
        );
        assert!(needs_follow(&report));
    }
}
