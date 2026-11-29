//! Les règles des BANDES-ANNONCES qui ne dessinent rien : le délai de
//! l'aperçu (`trailers/preview/previewDelay.ts`), le rappel discret des fiches
//! et le diagnostic du serveur mis en mots (`help/trailerHint.ts`), l'attente
//! du focus tenu sur un téléviseur (tv-core `cards/trailerPreviewDwell.ts`) —
//! à l'identique.
//!
//! Ce qui se JOUE dépend du mode, et se lit dans les fonctions du domaine
//! (`FEATURES`) : sans serveur Tentacle, ni relais ni aperçu — sur un
//! téléviseur, il reste les bandes-annonces LOCALES de Jellyfin.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use crate::extensions::text::{field, object_like};
use crate::text::js_trim;
use crate::watch_together::js_num::js_round;

/// Les choix offerts (ms), du plus vif au plus posé ; le défaut.
pub const TRAILER_PREVIEW_DELAYS: &[f64] = &[500.0, 800.0, 1200.0, 2000.0];
pub const DEFAULT_TRAILER_PREVIEW_DELAY: f64 = 800.0;
/// Le web et le bureau : la demande à 400 ms pour une image à 800 ms ; jamais avant 200 ms de survol.
pub const WEB_TRAILER_PREVIEW_PACE: TrailerPreviewPace = TrailerPreviewPace {
    floor_ms: 200.0,
    lead_ms: 400.0,
};
/// Le focus tenu avant que la session d'aperçu d'une carte ne se monte (téléviseurs).
pub const PREVIEW_SESSION_DWELL_MS: f64 = 250.0;
/// Les fiches où une bande-annonce est attendue.
pub const TRAILER_HINT_ITEM_TYPES: &[&str] = &["Movie", "Series"];

/// Le pas d'une plateforme : sous `floor_ms` de survol ou de focus rien n'est
/// demandé ; `lead_ms`, l'avance entre la demande et la première image.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerPreviewPace")]
pub struct TrailerPreviewPace {
    pub floor_ms: f64,
    pub lead_ms: f64,
}

/// `Number(texte)` : un littéral numérique de JavaScript, blancs rognés ;
/// vide vaut 0, tout le reste `NaN`.
pub fn js_string_to_number(text: &str) -> f64 {
    let text = js_trim(text);
    if text.is_empty() {
        return 0.0;
    }
    let radix = |digits: &str, radix: u32| match u64::from_str_radix(digits, radix) {
        Ok(value) if !digits.starts_with(['+', '-']) => value as f64,
        _ => f64::NAN,
    };
    match text.get(..2).map(str::to_ascii_lowercase).as_deref() {
        Some("0x") => return radix(&text[2..], 16),
        Some("0o") => return radix(&text[2..], 8),
        Some("0b") => return radix(&text[2..], 2),
        _ => {}
    }
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if unsigned == "Infinity" {
        return if text.starts_with('-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent.strip_prefix(['+', '-']).unwrap_or(exponent))),
        None => (unsigned, None),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let well_formed = digits(whole)
        && digits(fraction)
        && !(whole.is_empty() && fraction.is_empty())
        && exponent.is_none_or(|exponent| !exponent.is_empty() && digits(exponent));
    if well_formed {
        text.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// Une valeur gardée (texte ou nombre) → un choix offert ; tout le reste → le défaut.
pub fn parse_trailer_preview_delay(raw: &Value, choices: &[f64]) -> f64 {
    let value = match raw {
        Value::String(text) if !js_trim(text).is_empty() => Some(js_string_to_number(text)),
        other => other.as_f64(),
    };
    value
        .filter(|value| choices.contains(value))
        .unwrap_or(DEFAULT_TRAILER_PREVIEW_DELAY)
}

/// Les temps d'une machine d'aperçu pour un délai choisi : la révélation AU
/// délai, la demande avant lui — jamais sous le plancher de la plateforme.
pub fn trailer_preview_timing_for(base: &Value, delay_ms: &Value, pace: TrailerPreviewPace) -> Value {
    let delay = parse_trailer_preview_delay(delay_ms, TRAILER_PREVIEW_DELAYS);
    let intent_ms = delay.min(pace.floor_ms.max(delay - pace.lead_ms));
    let mut timing: Map<String, Value> = base.as_object().cloned().unwrap_or_default();
    timing.insert("intentMs".to_owned(), Value::from(intent_ms));
    timing.insert("revealMs".to_owned(), Value::from(delay));
    Value::Object(timing)
}

/// Ce qu'il reste à attendre (ms) avant de monter la session d'un focus arrivé à `since`.
pub fn preview_session_dwell_left(since: f64, now: f64) -> f64 {
    (since + PREVIEW_SESSION_DWELL_MS - now).max(0.0)
}

/// Faut-il poser le rappel « Vous ne voyez pas les bandes-annonces ? » sur
/// cette fiche ? Faute de savoir — liste pas arrivée, diagnostic inconnu,
/// préférence pas lue —, non.
pub fn should_show_trailer_hint(input: &Value) -> bool {
    let flag = |name: &str| field(input, name).and_then(Value::as_bool);
    let expected = field(input, "itemType")
        .and_then(Value::as_str)
        .is_some_and(|kind| TRAILER_HINT_ITEM_TYPES.contains(&kind));
    let misconfigured = object_like(field(input, "readiness"))
        .and_then(|readiness| field(readiness, "state"))
        .and_then(Value::as_str)
        == Some("misconfigured");
    expected
        && flag("trailerSettled") == Some(true)
        && flag("trailerVisible") != Some(true)
        && flag("dismissed") == Some(false)
        && misconfigured
}

/// Une raison du diagnostic, prête à dire : la clé de l'espace `trailerHelp` et ses valeurs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryTrailerReasonText")]
pub struct TrailerReasonText {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub reason: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "{ percent: number }")]
    pub values: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerReadinessSummary")]
pub struct TrailerReadinessSummary {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub state: crate::wire::FixedStr,
    /// La phrase d'état (espace `trailerHelp`).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub message_key: crate::wire::FixedStr,
    /// Les causes, dans l'ordre où les traiter (vide quand tout est réglé).
    pub reasons: Vec<TrailerReasonText>,
}

/// L'ordre du guide : l'extension, puis les médiathèques, puis l'actualisation.
const REASONS: &[(&str, &str)] = &[
    ("tmdb-plugin-disabled", "reasonTmdbPluginDisabled"),
    ("tmdb-fetcher-disabled", "reasonTmdbFetcherDisabled"),
    ("few-trailers", "reasonFewTrailers"),
];

/// Le diagnostic du serveur, mis en mots pour le guide ; rien quand il n'y a
/// rien à dire (inconnu, absent).
pub fn describe_trailer_readiness(readiness: &Value) -> Option<TrailerReadinessSummary> {
    let readiness = object_like(Some(readiness))?;
    let state = field(readiness, "state").and_then(Value::as_str);
    if state == Some("unknown") {
        return None;
    }
    if state == Some("ready") {
        return Some(TrailerReadinessSummary {
            state: "ready",
            message_key: "statusReady",
            reasons: Vec::new(),
        });
    }
    let given: Vec<&str> = field(readiness, "reasons")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let coverage = field(readiness, "coverage").and_then(Value::as_f64).unwrap_or(0.0);
    let reasons = REASONS
        .iter()
        .filter(|(reason, _)| given.contains(reason))
        .map(|(reason, key)| TrailerReasonText {
            reason,
            key,
            values: (*reason == "few-trailers").then(|| serde_json::json!({ "percent": js_round(coverage * 100.0) })),
        })
        .collect();
    Some(TrailerReadinessSummary {
        state: "misconfigured",
        message_key: "statusMisconfigured",
        reasons,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_becomes_a_number_the_way_javascript_reads_it() {
        // Relevé sous node : Number(texte) pour chacun.
        let cases: [(&str, f64); 12] = [
            ("800", 800.0),
            (" 1200\n", 1200.0),
            ("8e2", 800.0),
            ("0x320", 800.0),
            ("800.0", 800.0),
            ("", 0.0),
            (".5", 0.5),
            ("5.", 5.0),
            ("-2000", -2000.0),
            ("+500", 500.0),
            ("0b11", 3.0),
            ("1E3", 1000.0),
        ];
        for (text, expected) in cases {
            assert_eq!(js_string_to_number(text), expected, "{text:?}");
        }
        for text in [
            "800ms", "huit", "1e", ".", "0x", "--5", "1_000", "inf", "nan", "infinity", "0x-1", "1.2.3", "e5",
        ] {
            assert!(js_string_to_number(text).is_nan(), "{text:?}");
        }
        assert_eq!(js_string_to_number("-Infinity"), f64::NEG_INFINITY);
    }
}
