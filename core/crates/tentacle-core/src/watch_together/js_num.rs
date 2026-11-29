//! Les NOMBRES à la manière de JavaScript.
//!
//! Le moteur d'origine calcule tout en flottants (`number`) : positions en
//! ticks, heures en millisecondes, vitesses. Pour rendre EXACTEMENT la même
//! chose, le cœur garde ces grandeurs en `f64` et reprend les arrondis de
//! JavaScript, pas ceux de Rust. Sur le réseau (`to_wire_json`), un nombre
//! entier s'écrit sans partie décimale, comme `JSON.stringify` : le contrat
//! du serveur est gelé.

use std::io;

use serde::Serialize;
use serde_json::ser::{CompactFormatter, Formatter};

/// `Math.round` : l'entier le plus proche, la demie vers +∞ (`-2.5` → `-2`),
/// là où `f64::round` l'éloigne de zéro.
pub fn js_round(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    let floor = value.floor();
    if value - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// `Number(value.toFixed(3))` : trois décimales, relues comme un nombre.
pub fn to_fixed_3(value: f64) -> f64 {
    format!("{value:.3}").parse().unwrap_or(value)
}

/// Le délai d'un `setTimeout` : tronqué à la milliseconde, jamais négatif.
pub fn timer_delay_ms(delay: f64) -> f64 {
    if delay.is_finite() && delay > 0.0 {
        delay.trunc()
    } else {
        0.0
    }
}

/// `Math.max` : un opérande illisible (NaN) rend NaN, là où `f64::max` l'ignore.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

/// `Math.min`, avec la même règle pour NaN.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

/// Au-delà, un `f64` ne tient plus tous les entiers (2^53).
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_992.0;

/// Écrit les nombres comme `JSON.stringify` : un flottant entier s'écrit `5`,
/// pas `5.0`. Tout le reste est le JSON compact de serde.
struct JsFormatter;

impl Formatter for JsFormatter {
    fn write_f64<W: ?Sized + io::Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        if value.fract() == 0.0 && value.abs() < MAX_SAFE_INTEGER {
            // La garde ci-dessus borne la conversion : aucun dépassement.
            write!(writer, "{}", value as i64)
        } else {
            CompactFormatter.write_f64(writer, value)
        }
    }
}

/// Le JSON qui part sur le réseau : celui que `JSON.stringify` aurait écrit
/// (le contrat du serveur est gelé — un entier n'y prend pas de décimale).
pub fn to_wire_json<T: Serialize>(value: &T) -> Option<String> {
    let mut bytes = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut bytes, JsFormatter);
    value.serialize(&mut serializer).ok()?;
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_sends_the_half_towards_plus_infinity() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(-2.51), -3.0);
        assert_eq!(js_round(0.499_999_999_999_999_94), 0.0);
        assert_eq!(js_round(1.0), 1.0);
    }

    #[test]
    fn max_and_min_let_an_unreadable_number_through() {
        assert!(js_max(0.0, f64::NAN).is_nan());
        assert!(js_min(f64::NAN, 1.0).is_nan());
        assert_eq!(js_max(0.0, -3.0), 0.0);
        assert_eq!(js_min(0.05, 0.2), 0.05);
    }

    #[test]
    fn to_fixed_drops_the_binary_noise() {
        // 190 × 0,005 rend 0,9500000000000001 en JavaScript comme en Rust.
        assert_eq!(to_fixed_3(190.0 * 0.005), 0.95);
        assert_eq!(to_fixed_3(1.0), 1.0);
    }

    #[test]
    fn a_timer_delay_is_a_whole_number_of_milliseconds() {
        assert_eq!(timer_delay_ms(180.9), 180.0);
        assert_eq!(timer_delay_ms(-4.0), 0.0);
        assert_eq!(timer_delay_ms(f64::NAN), 0.0);
    }

    #[derive(Serialize)]
    struct Sample {
        ticks: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        rtt: Option<f64>,
    }

    #[test]
    fn whole_numbers_are_written_without_a_fraction() {
        let whole = Sample {
            ticks: 50_000_000.0,
            rtt: Some(42.0),
        };
        assert_eq!(to_wire_json(&whole).unwrap(), r#"{"ticks":50000000,"rtt":42}"#);
        let fractional = Sample { ticks: 12.5, rtt: None };
        assert_eq!(to_wire_json(&fractional).unwrap(), r#"{"ticks":12.5}"#);
    }
}
