//! Les choix de « Vous regardez encore ? » dits en mots — UNE règle pour les
//! Réglages du web et du bureau, le panneau du miroir, le mobile et les
//! téléviseurs.
//!
//! Portage à l'identique de `playback/stillWatchingChoices.ts` (shared). Les
//! durées viennent de la liste FERMÉE du contrat (`settings.rs`) ; chaque
//! client traduit la clé rendue (`preferences:`), avec son compte. Une valeur
//! réglée hors de la liste (bornée par le serveur) n'a pas de libellé à elle :
//! aucun choix n'est coché, le réglage reste.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings::{STILL_WATCHING_AFTER_CHOICES_MS, STILL_WATCHING_COUNTDOWN_CHOICES_MS};
use crate::playback::js_number::js_round;

/// Un libellé à traduire : sa clé `preferences:`, et le nombre qu'elle
/// accorde. ⚠️ Des clés i18n : elles ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StillWatchingChoiceLabel {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub count: Option<f64>,
}

/// Un choix offert : sa durée en millisecondes, et ce qu'il dit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StillWatchingChoice {
    pub ms: f64,
    pub label: StillWatchingChoiceLabel,
}

const HOUR_MS: f64 = 3_600_000.0;
const MINUTE_MS: f64 = 60_000.0;

const fn label(key: &'static str, count: Option<f64>) -> StillWatchingChoiceLabel {
    StillWatchingChoiceLabel { key, count }
}

/// « 1 heure », « 1 h 30 », « 2 heures »… — le temps avant la question.
pub fn still_watching_after_label(ms: f64) -> StillWatchingChoiceLabel {
    if ms % HOUR_MS == 0.0 {
        return label("preferences:stillWatchingHours", Some(ms / HOUR_MS));
    }
    if ms == HOUR_MS * 1.5 {
        return label("preferences:stillWatchingHourHalf", None);
    }
    label(
        "preferences:stillWatchingHours",
        Some(js_round((ms / HOUR_MS) * 10.0) / 10.0),
    )
}

/// « 10 secondes », « 30 secondes », « 1 minute » — le temps pour répondre.
pub fn still_watching_countdown_label(ms: f64) -> StillWatchingChoiceLabel {
    if ms == MINUTE_MS {
        return label("preferences:stillWatchingMinute", None);
    }
    label("preferences:stillWatchingSeconds", Some(js_round(ms / 1000.0)))
}

/// « Demander après » : 1 h, 1 h 30, 2 h, 3 h.
pub fn still_watching_after_choices() -> [StillWatchingChoice; 4] {
    STILL_WATCHING_AFTER_CHOICES_MS.map(|ms| StillWatchingChoice {
        ms,
        label: still_watching_after_label(ms),
    })
}

/// « Temps pour répondre » : 10 s, 30 s, 1 minute.
pub fn still_watching_countdown_choices() -> [StillWatchingChoice; 3] {
    STILL_WATCHING_COUNTDOWN_CHOICES_MS.map(|ms| StillWatchingChoice {
        ms,
        label: still_watching_countdown_label(ms),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    #[test]
    fn the_time_before_the_question_is_said_in_hours_with_an_hour_and_a_half_apart() {
        let hours = |count| label("preferences:stillWatchingHours", Some(count));
        assert_eq!(still_watching_after_label(3_600_000.0), hours(1.0));
        assert_eq!(
            still_watching_after_label(5_400_000.0),
            label("preferences:stillWatchingHourHalf", None)
        );
        assert_eq!(still_watching_after_label(7_200_000.0), hours(2.0));
        assert_eq!(still_watching_after_label(9_000_000.0), hours(2.5));
    }

    #[test]
    fn the_answer_delay_is_said_in_seconds_with_the_minute_apart() {
        let seconds = |count| label("preferences:stillWatchingSeconds", Some(count));
        assert_eq!(still_watching_countdown_label(10_000.0), seconds(10.0));
        assert_eq!(still_watching_countdown_label(30_000.0), seconds(30.0));
        assert_eq!(
            still_watching_countdown_label(60_000.0),
            label("preferences:stillWatchingMinute", None)
        );
    }

    #[test]
    fn the_choices_are_the_closed_list_of_the_contract() {
        assert_eq!(
            still_watching_after_choices().map(|choice| choice.ms),
            STILL_WATCHING_AFTER_CHOICES_MS
        );
        assert_eq!(
            still_watching_countdown_choices().map(|choice| choice.ms),
            STILL_WATCHING_COUNTDOWN_CHOICES_MS
        );
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<f64, serde_json::Value>("playback/stillWatching.choices.cases.json");
        assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
        for case in cases {
            let actual = json!({
                "after": still_watching_after_label(case.input),
                "countdown": still_watching_countdown_label(case.input),
                "afterChoices": still_watching_after_choices(),
                "countdownChoices": still_watching_countdown_choices(),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
