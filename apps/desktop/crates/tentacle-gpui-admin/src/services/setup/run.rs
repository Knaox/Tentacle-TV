//! Un passage d'installation des greffons de passages (`segmentRunModel.ts`, contrat GELÉ
//! `segmentPluginsContract.ts`), lu sans faire confiance à la forme : ses étapes pendant qu'il
//! tourne, puis un mot par greffon, le redémarrage, les réglages.
use serde_json::Value;

/// Les trois greffons, dans l'ordre de l'écran : clé, dépôt (rapproché du rapport des réglages).
pub const PLUGINS: [(&str, &str); 3] = [
    ("introSkipper", "https://github.com/intro-skipper/intro-skipper"),
    ("theIntroDb", "https://github.com/TheIntroDB/jellyfin-plugin"),
    ("skipMeDb", "https://github.com/intro-skipper/skipme.db-plugin"),
];

/// Les étapes affichées pendant un passage, dans l'ordre.
pub const STEPS: [&str; 4] = ["repositories", "installing", "restarting", "configuring"];

const PHASES: [&str; 6] = [
    "idle",
    "repositories",
    "installing",
    "restarting",
    "configuring",
    "done",
];
const OUTCOMES: [&str; 7] = [
    "present",
    "installed",
    "enabled",
    "repo-offline",
    "unavailable",
    "too-old",
    "failed",
];
const RESTARTS: [&str; 5] = ["not-needed", "done", "deferred-playing", "timeout", "failed"];
const ERRORS: [&str; 4] = ["not-configured", "unreachable", "rejected", "invalid"];

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub phase: String,
    pub running: bool,
    pub finished: bool,
    /// Un mot par greffon (`PLUGINS`), `None` : en attente.
    pub outcomes: Vec<Option<String>>,
    pub restart: Option<String>,
    pub configured: Option<bool>,
    pub error: Option<String>,
}

fn one_of(list: &[&str], value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    list.contains(&text).then(|| text.to_owned())
}

pub fn read_run(raw: &Value) -> Option<Run> {
    let phase = one_of(&PHASES, raw.get("phase"))?;
    let listed = raw.get("plugins").and_then(Value::as_array);
    let outcomes = PLUGINS
        .iter()
        .map(|(key, _)| {
            let entry = listed?
                .iter()
                .find(|entry| entry.get("key").and_then(Value::as_str) == Some(key));
            one_of(&OUTCOMES, entry?.get("outcome"))
        })
        .collect();
    Some(Run {
        phase,
        running: raw.get("running") == Some(&Value::Bool(true)),
        finished: raw.get("finishedAt").and_then(Value::as_str).is_some(),
        outcomes,
        restart: one_of(&RESTARTS, raw.get("restart")),
        configured: raw.get("configured").and_then(Value::as_bool),
        error: one_of(&ERRORS, raw.get("error")),
    })
}

/// Où en est une étape : `done`, `running`, `pending`.
pub fn step_state(run: &Run, step: &str) -> &'static str {
    if !run.running {
        return "done";
    }
    let Some(current) = STEPS.iter().position(|known| *known == run.phase) else {
        return "pending";
    };
    let index = STEPS.iter().position(|known| *known == step).unwrap_or(usize::MAX);
    match index.cmp(&current) {
        std::cmp::Ordering::Less => "done",
        std::cmp::Ordering::Equal => "running",
        std::cmp::Ordering::Greater => "pending",
    }
}

/// Le greffon est en place (`isSegmentPluginInPlace`).
pub fn in_place(outcome: Option<&str>) -> Option<bool> {
    outcome.map(|outcome| matches!(outcome, "present" | "installed" | "enabled"))
}

/// Un passage fini qui mérite « Redémarrer maintenant » : différé parce que quelqu'un regardait.
pub fn offers_restart_anyway(run: Option<&Run>) -> bool {
    run.is_some_and(|run| !run.running && run.restart.as_deref() == Some("deferred-playing"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_run_reads_without_trusting_its_shape() {
        let run = read_run(&json!({
            "phase": "installing", "running": true, "finishedAt": null,
            "plugins": [{ "key": "theIntroDb", "outcome": "installed" }, { "key": "skipMeDb", "outcome": "nope" }],
            "restart": null, "configured": null, "error": "teapot"
        }))
        .expect("passage");
        assert_eq!(run.outcomes, vec![None, Some("installed".into()), None]);
        assert_eq!(run.error, None);
        assert_eq!(step_state(&run, "repositories"), "done");
        assert_eq!(step_state(&run, "installing"), "running");
        assert_eq!(step_state(&run, "configuring"), "pending");
        assert!(read_run(&json!({ "phase": "lost" })).is_none());
    }

    #[test]
    fn restart_now_only_after_a_run_deferred_by_a_viewer() {
        let mut run = read_run(&json!({ "phase": "done", "restart": "deferred-playing" })).expect("passage");
        assert!(offers_restart_anyway(Some(&run)));
        run.running = true;
        assert!(!offers_restart_anyway(Some(&run)));
        assert!(!offers_restart_anyway(None));
    }
}
