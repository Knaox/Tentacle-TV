//! « Essayer » — voir « Vous regardez encore ? » sans attendre des heures de
//! lecture.
//!
//! Portage à l'identique de `playback/stillWatchingTrial.ts` (shared). Un
//! geste des Réglages arme UN essai : à la prochaine lecture, la question
//! paraît au bout de `STILL_WATCHING_TRIAL_AFTER_MS` de lecture sans geste au
//! lieu de l'heure et demie réglée. Tout le reste est le VRAI comportement :
//! le même encart, le même décompte (celui du réglage), la même pause à
//! l'expiration.
//!
//! - L'essai ne vit que dans la mémoire de l'application (jamais stocké,
//!   jamais envoyé au compte) : un redémarrage l'oublie.
//! - Il se consomme quand la question est POSÉE : « Continuer » ou la pause,
//!   et le minuteur revient au réglage du compte.
//! - Oublié, il s'éteint seul après `STILL_WATCHING_TRIAL_TTL_MS` : une
//!   question à vingt secondes ne doit pas surprendre une soirée plus tard.
//! - Il ne rallume rien : réglage coupé, pas de question, essai ou non.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings::StillWatchingSettings;
use crate::playback::recovery::js_min;

/// Le temps de lecture sans geste avant la question, pendant l'essai.
pub const STILL_WATCHING_TRIAL_AFTER_MS: f64 = 20_000.0;
/// Au-delà, un essai jamais joué s'éteint.
pub const STILL_WATCHING_TRIAL_TTL_MS: f64 = 10.0 * 60_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingTrial {
    pub armed_at: f64,
}

pub fn arm_still_watching_trial(now: f64) -> StillWatchingTrial {
    StillWatchingTrial { armed_at: now }
}

/// L'essai attend-il encore sa lecture ? Une horloge qui recule ne le prolonge pas.
pub fn still_watching_trial_live(trial: Option<&StillWatchingTrial>, now: f64) -> bool {
    trial.is_some_and(|trial| now >= trial.armed_at && now - trial.armed_at < STILL_WATCHING_TRIAL_TTL_MS)
}

/// Le temps qui reste avant que l'essai s'éteigne de lui-même ; 0 s'il n'y en a pas.
pub fn still_watching_trial_remaining_ms(trial: Option<&StillWatchingTrial>, now: f64) -> f64 {
    match trial {
        Some(trial) if still_watching_trial_live(Some(trial), now) => {
            STILL_WATCHING_TRIAL_TTL_MS - (now - trial.armed_at)
        }
        _ => 0.0,
    }
}

/// Le réglage que le minuteur applique : celui du compte, la question avancée
/// pendant l'essai — jamais reculée, et jamais rallumée.
pub fn with_still_watching_trial(
    settings: &StillWatchingSettings,
    trial: Option<&StillWatchingTrial>,
    now: f64,
) -> StillWatchingSettings {
    if !settings.enabled || !still_watching_trial_live(trial, now) {
        return *settings;
    }
    StillWatchingSettings {
        after_ms: js_min(settings.after_ms, STILL_WATCHING_TRIAL_AFTER_MS),
        ..*settings
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;
    use crate::playback::still_watching::settings::DEFAULT_STILL_WATCHING_SETTINGS;

    const T0: f64 = 1_000_000.0;

    #[test]
    fn it_brings_the_question_forward_to_twenty_seconds_and_keeps_the_countdown() {
        let trial = arm_still_watching_trial(T0);
        let settings = StillWatchingSettings {
            countdown_ms: 30_000.0,
            ..DEFAULT_STILL_WATCHING_SETTINGS
        };
        assert_eq!(
            with_still_watching_trial(&settings, Some(&trial), T0 + 5_000.0),
            StillWatchingSettings {
                enabled: true,
                after_ms: STILL_WATCHING_TRIAL_AFTER_MS,
                countdown_ms: 30_000.0
            }
        );
    }

    #[test]
    fn outside_a_trial_the_setting_is_untouched_and_a_disabled_question_stays_off() {
        let settings = DEFAULT_STILL_WATCHING_SETTINGS;
        assert_eq!(with_still_watching_trial(&settings, None, T0), settings);
        let disabled = StillWatchingSettings {
            enabled: false,
            ..settings
        };
        let trial = arm_still_watching_trial(T0);
        assert_eq!(with_still_watching_trial(&disabled, Some(&trial), T0), disabled);
    }

    #[test]
    fn forgotten_it_goes_out_after_ten_minutes_and_a_clock_going_back_does_not_extend_it() {
        let trial = arm_still_watching_trial(T0);
        let live = |now| still_watching_trial_live(Some(&trial), now);
        assert!(live(T0 + STILL_WATCHING_TRIAL_TTL_MS - 1.0));
        assert!(!live(T0 + STILL_WATCHING_TRIAL_TTL_MS));
        assert!(!live(T0 - 1.0));
        assert_eq!(
            still_watching_trial_remaining_ms(Some(&trial), T0 + 60_000.0),
            STILL_WATCHING_TRIAL_TTL_MS - 60_000.0
        );
        assert_eq!(
            still_watching_trial_remaining_ms(Some(&trial), T0 + STILL_WATCHING_TRIAL_TTL_MS),
            0.0
        );
        assert_eq!(still_watching_trial_remaining_ms(None, T0), 0.0);
    }

    #[derive(Deserialize)]
    struct Input {
        settings: StillWatchingSettings,
        trial: Option<StillWatchingTrial>,
        now: f64,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/stillWatching.trial.cases.json");
        assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let trial = input.trial.as_ref();
            let actual = json!({
                "armed": arm_still_watching_trial(input.now),
                "live": still_watching_trial_live(trial, input.now),
                "remainingMs": still_watching_trial_remaining_ms(trial, input.now),
                "settings": with_still_watching_trial(&input.settings, trial, input.now),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
