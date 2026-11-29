//! Des réglages de lecture TOUJOURS complets et sains.
//!
//! Portage à l'identique de `normalizePlaybackSettings` (`playbackSettings.ts`,
//! shared) : une réponse partielle, une colonne farfelue, un cache d'une
//! vieille version — chaque champ illisible retombe sur son défaut, jamais de
//! refus. C'est par ici que passe tout réglage venu de l'extérieur (serveur,
//! stockage de l'appareil) avant d'être donné aux règles des passages.

use serde_json::{Map, Value};

use super::settings::{
    BEFORE_END_DEFAULT, BEFORE_END_MAX_RULES, BeforeEndMode, BeforeEndRule, BeforeEndTarget,
    NEXT_BEFORE_END_PERCENT_MAX, NEXT_BEFORE_END_PERCENT_MIN, NEXT_BEFORE_END_SECONDS_MAX, NEXT_BEFORE_END_SECONDS_MIN,
    NEXT_COUNTDOWN_MAX_MS, NEXT_COUNTDOWN_MIN_MS, NextEpisodeSettings, NextEpisodeTrigger, PlaybackSettings,
    SEGMENT_AUTO_DELAY_MAX_MS, SegmentAction, SegmentSettings, default_playback_settings,
};
use crate::playback::js_number::js_round;

/// Les champs d'un « objet » au sens de `typeof raw === "object" && raw !==
/// null` : un tableau en est un aussi, sans aucun champ nommé.
enum Fields<'a> {
    NotAnObject,
    Object(Option<&'a Map<String, Value>>),
}

fn fields(raw: Option<&Value>) -> Fields<'_> {
    match raw {
        Some(Value::Object(map)) => Fields::Object(Some(map)),
        Some(Value::Array(_)) => Fields::Object(None),
        _ => Fields::NotAnObject,
    }
}

fn field<'a>(map: Option<&'a Map<String, Value>>, key: &str) -> Option<&'a Value> {
    map.and_then(|map| map.get(key))
}

/// `typeof value !== "number"` → le défaut ; sinon l'entier borné.
fn clamp_int(value: Option<&Value>, min: f64, max: f64, fallback: f64) -> f64 {
    match value.and_then(Value::as_f64) {
        Some(number) if value.is_some_and(Value::is_number) => max.min(min.max(js_round(number))),
        _ => fallback,
    }
}

fn boolean_field(value: Option<&Value>, fallback: bool) -> bool {
    value.and_then(Value::as_bool).unwrap_or(fallback)
}

fn segment_action(value: Option<&Value>) -> Option<SegmentAction> {
    match value.and_then(Value::as_str)? {
        "button" => Some(SegmentAction::Button),
        "auto" => Some(SegmentAction::Auto),
        "off" => Some(SegmentAction::Off),
        _ => None,
    }
}

fn normalize_segment(raw: Option<&Value>, defaults: &SegmentSettings) -> SegmentSettings {
    let Fields::Object(map) = fields(raw) else {
        return *defaults;
    };
    SegmentSettings {
        action: segment_action(field(map, "action")).unwrap_or(defaults.action),
        countdown_visible: boolean_field(field(map, "countdownVisible"), defaults.countdown_visible),
        auto_delay_ms: clamp_int(
            field(map, "autoDelayMs"),
            0.0,
            SEGMENT_AUTO_DELAY_MAX_MS,
            defaults.auto_delay_ms,
        ),
    }
}

fn normalize_target(raw: Option<&Value>, defaults: &BeforeEndTarget) -> BeforeEndTarget {
    let Fields::Object(map) = fields(raw) else {
        return *defaults;
    };
    let mode = match field(map, "mode").and_then(Value::as_str) {
        Some("seconds") => BeforeEndMode::Seconds,
        Some("percent") => BeforeEndMode::Percent,
        _ => defaults.mode,
    };
    let (min, max) = match mode {
        BeforeEndMode::Percent => (NEXT_BEFORE_END_PERCENT_MIN, NEXT_BEFORE_END_PERCENT_MAX),
        BeforeEndMode::Seconds => (NEXT_BEFORE_END_SECONDS_MIN, NEXT_BEFORE_END_SECONDS_MAX),
    };
    let fallback = if defaults.mode == mode {
        defaults.value
    } else if mode == BeforeEndMode::Percent {
        98.0
    } else {
        45.0
    };
    BeforeEndTarget {
        mode,
        value: clamp_int(field(map, "value"), min, max, fallback),
    }
}

fn normalize_rules(raw: Option<&Value>) -> Vec<BeforeEndRule> {
    let Some(entries) = raw.and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut rules = Vec::new();
    for entry in entries.iter().take(BEFORE_END_MAX_RULES) {
        let Fields::Object(map) = fields(Some(entry)) else {
            continue;
        };
        let mut library_ids: Vec<String> = Vec::new();
        for id in field(map, "libraryIds").and_then(Value::as_array).into_iter().flatten() {
            if let Some(id) = id.as_str().filter(|id| !id.is_empty())
                && !library_ids.iter().any(|known| known == id)
            {
                library_ids.push(id.to_owned());
            }
        }
        // Une règle sans cible ne s'applique à rien : elle ne survit pas au tour.
        if library_ids.is_empty() {
            continue;
        }
        let target = normalize_target(Some(entry), &BEFORE_END_DEFAULT);
        rules.push(BeforeEndRule {
            library_ids,
            mode: target.mode,
            value: target.value,
        });
    }
    rules
}

fn normalize_next(raw: Option<&Value>, defaults: &NextEpisodeSettings) -> NextEpisodeSettings {
    let Fields::Object(map) = fields(raw) else {
        return NextEpisodeSettings {
            before_end_rules: Vec::new(),
            ..defaults.clone()
        };
    };
    // Migration douce : un cache ou une ligne d'avant porte
    // `nextBeforeEndSeconds` et rien d'autre. On le convertit une fois, au
    // lieu d'écraser son choix.
    let legacy_seconds = field(map, "nextBeforeEndSeconds").filter(|value| value.is_number());
    let legacy;
    let before_end_default = match (field(map, "beforeEndDefault"), legacy_seconds) {
        (None, Some(seconds)) => {
            legacy = serde_json::json!({ "mode": "seconds", "value": seconds });
            Some(&legacy)
        }
        (declared, _) => declared,
    };
    let next_trigger = match field(map, "nextTrigger").and_then(Value::as_str) {
        Some("outroStart") => NextEpisodeTrigger::OutroStart,
        Some("beforeEnd") => NextEpisodeTrigger::BeforeEnd,
        _ => defaults.next_trigger,
    };
    NextEpisodeSettings {
        next_card: boolean_field(field(map, "nextCard"), defaults.next_card),
        next_countdown: boolean_field(field(map, "nextCountdown"), defaults.next_countdown),
        next_countdown_ms: clamp_int(
            field(map, "nextCountdownMs"),
            NEXT_COUNTDOWN_MIN_MS,
            NEXT_COUNTDOWN_MAX_MS,
            defaults.next_countdown_ms,
        ),
        next_auto_play: boolean_field(field(map, "nextAutoPlay"), defaults.next_auto_play),
        next_final_card: boolean_field(field(map, "nextFinalCard"), defaults.next_final_card),
        next_trigger,
        before_end_enabled: boolean_field(field(map, "beforeEndEnabled"), defaults.before_end_enabled),
        before_end_default: normalize_target(before_end_default, &defaults.before_end_default),
        before_end_rules: normalize_rules(field(map, "beforeEndRules")),
    }
}

/// `value === "button" || value === "auto" || value === "off"`.
pub fn is_segment_action(value: &Value) -> bool {
    segment_action(Some(value)).is_some()
}

/// Rend TOUJOURS des réglages complets et sains.
pub fn normalize_playback_settings(raw: &Value) -> PlaybackSettings {
    let map = match fields(Some(raw)) {
        Fields::Object(map) => map,
        Fields::NotAnObject => None,
    };
    let defaults = default_playback_settings();
    PlaybackSettings {
        intro: normalize_segment(field(map, "intro"), &defaults.intro),
        outro: normalize_segment(field(map, "outro"), &defaults.outro),
        outro_film: normalize_segment(field(map, "outroFilm"), &defaults.outro_film),
        recap: normalize_segment(field(map, "recap"), &defaults.recap),
        preview: normalize_segment(field(map, "preview"), &defaults.preview),
        next: normalize_next(field(map, "next"), &defaults.next),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::parity;

    #[test]
    fn anything_unreadable_falls_back_to_the_shipped_settings() {
        for raw in [json!(null), json!("x"), json!(42), json!([]), json!({})] {
            assert_eq!(normalize_playback_settings(&raw), default_playback_settings(), "{raw}");
        }
    }

    #[test]
    fn an_old_cache_keeps_its_choice_instead_of_being_overwritten() {
        // Avant les règles par bibliothèque : un seul nombre de secondes.
        let old = json!({ "next": { "nextBeforeEndSeconds": 30, "nextTrigger": "beforeEnd" } });
        let next = normalize_playback_settings(&old).next;
        assert_eq!(
            (next.before_end_default.mode, next.before_end_default.value),
            (BeforeEndMode::Seconds, 30.0)
        );
        assert_eq!(next.next_trigger, NextEpisodeTrigger::BeforeEnd);
        // Une règle sans cible ne survit pas ; les doublons d'une cible non plus.
        let rules = json!({ "next": { "beforeEndRules": [
            { "libraryIds": [], "mode": "seconds", "value": 20 },
            { "libraryIds": ["a", "a", "", 3, "b"], "mode": "percent", "value": 250 },
        ] } });
        let next = normalize_playback_settings(&rules).next;
        assert_eq!(next.before_end_rules.len(), 1);
        assert_eq!(next.before_end_rules[0].library_ids, ["a", "b"]);
        assert_eq!(next.before_end_rules[0].value, NEXT_BEFORE_END_PERCENT_MAX);
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Value, PlaybackSettings>("playback/segments.normalizeSettings.cases.json");
        assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
        for case in cases {
            assert_eq!(normalize_playback_settings(&case.input), case.expected, "{}", case.name);
        }
    }
}
