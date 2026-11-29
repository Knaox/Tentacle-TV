//! « Vous regardez encore ? » — le réglage du COMPTE (serveur 1.30.0,
//! capacité `playback.stillWatching`) et son contrat
//! `GET/PUT /api/preferences/still-watching`.
//!
//! Portage à l'identique de `playback/stillWatchingSettings.ts` (shared). Une
//! préférence du compte, pas de l'appareil : réglée sur l'ordinateur, elle
//! vaut sur le téléphone et les téléviseurs. Chaque client en garde une COPIE
//! locale (`store.rs`) : le lecteur hors ligne la connaît.
//!
//! Activée par défaut : après `afterMs` de lecture sans le moindre geste, un
//! encart demande « Vous regardez encore ? » et laisse `countdownMs` pour
//! répondre ; sans réponse, la lecture se met en PAUSE (jamais un arrêt : la
//! position reste, « Reprendre » repart d'où l'on était).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::playback::js_number::js_round;
use crate::playback::recovery::{js_max, js_min};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingSettings {
    /// Demander « Vous regardez encore ? » après un long moment sans geste.
    pub enabled: bool,
    /// Le temps de LECTURE sans le moindre geste avant de demander, en ms.
    pub after_ms: f64,
    /// Le temps laissé pour répondre avant la pause, en ms.
    pub countdown_ms: f64,
}

/// Les durées proposées avant la question — une liste, pas un curseur : on
/// choisit une soirée, pas une minute.
pub const STILL_WATCHING_AFTER_CHOICES_MS: [f64; 4] = [3_600_000.0, 5_400_000.0, 7_200_000.0, 10_800_000.0];
/// Les délais de réponse proposés.
pub const STILL_WATCHING_COUNTDOWN_CHOICES_MS: [f64; 3] = [10_000.0, 30_000.0, 60_000.0];

/// Une heure et demie : deux épisodes d'une heure, ou un film, sans question.
pub const STILL_WATCHING_AFTER_DEFAULT_MS: f64 = 5_400_000.0;
/// Dix secondes pour répondre.
pub const STILL_WATCHING_COUNTDOWN_DEFAULT_MS: f64 = 10_000.0;

pub const STILL_WATCHING_AFTER_MIN_MS: f64 = 15.0 * 60_000.0;
pub const STILL_WATCHING_AFTER_MAX_MS: f64 = 6.0 * 3_600_000.0;
pub const STILL_WATCHING_COUNTDOWN_MIN_MS: f64 = 5_000.0;
pub const STILL_WATCHING_COUNTDOWN_MAX_MS: f64 = 120_000.0;

pub const DEFAULT_STILL_WATCHING_SETTINGS: StillWatchingSettings = StillWatchingSettings {
    enabled: true,
    after_ms: STILL_WATCHING_AFTER_DEFAULT_MS,
    countdown_ms: STILL_WATCHING_COUNTDOWN_DEFAULT_MS,
};

/// `GET /api/preferences/still-watching`, et la réponse du `PUT`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StillWatchingSettingsResponse {
    /// Le compte a déjà choisi (sinon : les défauts).
    pub stored: bool,
    pub settings: StillWatchingSettings,
}

/// Un nombre fini, arrondi et borné ; tout le reste retombe sur le défaut.
fn clamp_int(value: Option<&Value>, min: f64, max: f64, fallback: f64) -> f64 {
    match value.and_then(Value::as_f64).filter(|number| number.is_finite()) {
        Some(number) => js_min(max, js_max(min, js_round(number))),
        None => fallback,
    }
}

/// Toujours un réglage complet et sain : un champ illisible retombe sur son
/// défaut. `raw` est ce qu'on a lu (du stockage, du serveur), quel qu'il soit.
pub fn normalize_still_watching_settings(raw: &Value) -> StillWatchingSettings {
    let field = |name: &str| raw.as_object().and_then(|object| object.get(name));
    let default = DEFAULT_STILL_WATCHING_SETTINGS;
    StillWatchingSettings {
        enabled: field("enabled").and_then(Value::as_bool).unwrap_or(default.enabled),
        after_ms: clamp_int(
            field("afterMs"),
            STILL_WATCHING_AFTER_MIN_MS,
            STILL_WATCHING_AFTER_MAX_MS,
            default.after_ms,
        ),
        countdown_ms: clamp_int(
            field("countdownMs"),
            STILL_WATCHING_COUNTDOWN_MIN_MS,
            STILL_WATCHING_COUNTDOWN_MAX_MS,
            default.countdown_ms,
        ),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    #[test]
    fn enabled_by_default_an_hour_and_a_half_ten_seconds() {
        assert_eq!(
            normalize_still_watching_settings(&Value::Null),
            DEFAULT_STILL_WATCHING_SETTINGS
        );
        assert_eq!(
            DEFAULT_STILL_WATCHING_SETTINGS,
            StillWatchingSettings {
                enabled: true,
                after_ms: 5_400_000.0,
                countdown_ms: 10_000.0
            }
        );
    }

    #[test]
    fn far_fetched_values_are_clamped_and_unreadable_fields_fall_back() {
        let raw = json!({ "enabled": "oui", "afterMs": 1, "countdownMs": 1e9 });
        assert_eq!(
            normalize_still_watching_settings(&raw),
            StillWatchingSettings {
                enabled: true,
                after_ms: 15.0 * 60_000.0,
                countdown_ms: 120_000.0
            }
        );
        let kept = json!({ "enabled": false, "afterMs": 3_600_000.4, "countdownMs": "30000" });
        assert_eq!(
            normalize_still_watching_settings(&kept),
            StillWatchingSettings {
                enabled: false,
                after_ms: 3_600_000.0,
                countdown_ms: 10_000.0
            }
        );
        assert_eq!(
            normalize_still_watching_settings(&json!([1, 2])),
            DEFAULT_STILL_WATCHING_SETTINGS
        );
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Value, Value>("playback/stillWatching.settings.cases.json");
        assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
        for case in cases {
            // Le cas porte `raw` ; absent : `undefined` côté TypeScript.
            let raw = case.input.get("raw").unwrap_or(&Value::Null);
            assert_same_json(&normalize_still_watching_settings(raw), &case.expected, &case.name);
        }
    }
}
