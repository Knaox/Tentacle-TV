//! Le suivi d'un redémarrage du serveur (`restartMachine.ts`), sans fenêtre ni réseau : une suite
//! d'échantillons de `/api/health` fait avancer l'état.
//!
//! Le serveur est « revenu » quand un AUTRE processus répond — son `bootId` diffère de celui qui a
//! annoncé le redémarrage. Un serveur qui ne se nomme pas (d'avant 1.19.3) est revenu s'il a répondu
//! après une coupure constatée. Passé `STUCK_AFTER_MS`, le suivi continue, mais la page dit que le
//! serveur tarde : sans superviseur (Docker…), il ne repart pas seul.
use serde_json::Value;

pub const STUCK_AFTER_MS: u64 = 90_000;
/// Sans module en échec, l'annonce du retour s'efface d'elle-même.
pub const BACK_NOTICE_MS: u64 = 8_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadFailure {
    pub plugin_id: String,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum RestartPhase {
    #[default]
    Idle,
    Waiting {
        started_at: u64,
        /// Le processus qui a annoncé le redémarrage ; `None` s'il ne s'est pas nommé.
        from_boot_id: Option<String>,
        /// Ce qui l'a demandé (nom d'extension), pour le dire.
        label: Option<String>,
        saw_down: bool,
        stuck: bool,
    },
    Back {
        at: u64,
        label: Option<String>,
        failures: Vec<LoadFailure>,
    },
}

/// Un échantillon de `/api/health` : `None` = le serveur n'a pas répondu.
pub struct HealthSample<'a>(pub Option<&'a Value>);

/// Un geste vient de programmer un redémarrage. Deux gestes pendant le même n'en font qu'un.
pub fn start(current: &RestartPhase, from_boot_id: Option<String>, label: Option<String>, now: u64) -> RestartPhase {
    match current {
        RestartPhase::Waiting { .. } => current.clone(),
        _ => RestartPhase::Waiting {
            started_at: now,
            from_boot_id,
            label,
            saw_down: false,
            stuck: false,
        },
    }
}

/// Les modules serveur qui n'ont pas démarré, d'après le diagnostic de `/api/health`.
pub fn load_failures(health: &Value) -> Vec<LoadFailure> {
    let results = health
        .pointer("/pluginBackends/loadResults")
        .or_else(|| health.get("loadResults"));
    results
        .and_then(Value::as_array)
        .map(|results| {
            results
                .iter()
                .filter(|result| {
                    matches!(
                        result.get("status").and_then(Value::as_str),
                        Some("error" | "bad_export")
                    )
                })
                .map(|result| LoadFailure {
                    plugin_id: result.get("pluginId").and_then(Value::as_str).unwrap_or("").to_owned(),
                    detail: result.get("detail").and_then(Value::as_str).map(str::to_owned),
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn on_sample(phase: &RestartPhase, sample: HealthSample<'_>, now: u64) -> RestartPhase {
    let RestartPhase::Waiting {
        started_at,
        from_boot_id,
        label,
        saw_down,
        ..
    } = phase
    else {
        return phase.clone();
    };
    let stuck = now.saturating_sub(*started_at) >= STUCK_AFTER_MS;
    let Some(health) = sample.0 else {
        return RestartPhase::Waiting {
            started_at: *started_at,
            from_boot_id: from_boot_id.clone(),
            label: label.clone(),
            saw_down: true,
            stuck,
        };
    };
    let boot_id = health.get("bootId").and_then(Value::as_str);
    let replaced = match (from_boot_id, boot_id) {
        (Some(from), Some(now_id)) => from != now_id,
        _ => *saw_down,
    };
    if replaced {
        return RestartPhase::Back {
            at: now,
            label: label.clone(),
            failures: load_failures(health),
        };
    }
    RestartPhase::Waiting {
        started_at: *started_at,
        from_boot_id: from_boot_id.clone(),
        label: label.clone(),
        saw_down: *saw_down,
        stuck,
    }
}

/// L'intervalle de sonde : serré au début, où le serveur revient d'ordinaire, puis plus lâche.
pub fn poll_delay_ms(phase: &RestartPhase, now: u64) -> u64 {
    match phase {
        RestartPhase::Waiting { started_at, .. } if now.saturating_sub(*started_at) < 30_000 => 1_000,
        RestartPhase::Waiting { .. } => 3_000,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn waiting(from: Option<&str>) -> RestartPhase {
        start(
            &RestartPhase::Idle,
            from.map(str::to_owned),
            Some("Extension".to_owned()),
            1_000,
        )
    }

    #[test]
    fn the_server_is_back_when_another_process_answers() {
        let phase = waiting(Some("a"));
        let same = on_sample(&phase, HealthSample(Some(&json!({ "bootId": "a" }))), 2_000);
        assert!(matches!(same, RestartPhase::Waiting { .. }));
        let health = json!({ "bootId": "b", "pluginBackends": { "loadResults": [
            { "pluginId": "x", "status": "error", "detail": "boom" }, { "pluginId": "y", "status": "loaded" } ] } });
        let back = on_sample(&same, HealthSample(Some(&health)), 3_000);
        assert_eq!(
            back,
            RestartPhase::Back {
                at: 3_000,
                label: Some("Extension".to_owned()),
                failures: vec![LoadFailure {
                    plugin_id: "x".to_owned(),
                    detail: Some("boom".to_owned())
                }],
            }
        );
    }

    #[test]
    fn an_unnamed_server_is_back_after_an_outage() {
        let phase = waiting(None);
        let up = on_sample(&phase, HealthSample(Some(&json!({}))), 2_000);
        assert!(matches!(up, RestartPhase::Waiting { saw_down: false, .. }));
        let down = on_sample(&up, HealthSample(None), 3_000);
        let back = on_sample(&down, HealthSample(Some(&json!({}))), 4_000);
        assert!(matches!(back, RestartPhase::Back { .. }));
    }

    #[test]
    fn after_ninety_seconds_the_server_is_late_and_probing_slows() {
        let phase = waiting(Some("a"));
        assert_eq!(poll_delay_ms(&phase, 2_000), 1_000);
        assert_eq!(poll_delay_ms(&phase, 40_000), 3_000);
        let late = on_sample(&phase, HealthSample(None), 1_000 + STUCK_AFTER_MS);
        assert!(matches!(late, RestartPhase::Waiting { stuck: true, .. }));
        // Un second geste pendant l'attente ne la recommence pas.
        assert_eq!(start(&late, Some("z".to_owned()), None, 99_999), late);
    }
}
