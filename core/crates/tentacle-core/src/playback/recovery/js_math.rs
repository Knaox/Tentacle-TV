//! `Math.max`, `Math.min`, `Math.ceil`, `Math.floor` à la manière de
//! JavaScript — les règles de la reprise comparent des instants et des
//! durées en `number`.
//!
//! `f64::max` et `f64::min` IGNORENT un NaN ; JavaScript le propage. Et
//! `Math.max(-0, 0)` vaut `+0`, là où Rust ne promet rien.

/// `Math.max(a, b)`.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == b {
        // Égaux : seuls les deux zéros se distinguent encore, +0 l'emporte.
        return if a.is_sign_negative() { b } else { a };
    }
    if a > b { a } else { b }
}

/// `Math.min(a, b)`.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == b {
        return if a.is_sign_negative() { a } else { b };
    }
    if a < b { a } else { b }
}

/// `typeof n === "number" && Number.isFinite(n) && n > 0` sur une valeur
/// facultative (`null` et `undefined` n'en sont pas).
pub fn js_positive(value: Option<f64>) -> Option<f64> {
    value.filter(|number| number.is_finite() && *number > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_and_min_propagate_nan() {
        assert!(js_max(f64::NAN, 1.0).is_nan());
        assert!(js_max(1.0, f64::NAN).is_nan());
        assert!(js_min(f64::NAN, 1.0).is_nan());
        assert_eq!(js_max(1.0, 2.0), 2.0);
        assert_eq!(js_min(1.0, 2.0), 1.0);
        assert_eq!(js_max(f64::NEG_INFINITY, 0.0), 0.0);
        assert_eq!(js_min(f64::INFINITY, 7.0), 7.0);
    }

    #[test]
    fn the_positive_zero_wins_a_maximum_and_loses_a_minimum() {
        assert!(js_max(-0.0, 0.0).is_sign_positive());
        assert!(js_max(0.0, -0.0).is_sign_positive());
        assert!(js_min(-0.0, 0.0).is_sign_negative());
        assert!(js_min(0.0, -0.0).is_sign_negative());
    }

    #[test]
    fn positive_keeps_only_finite_numbers_above_zero() {
        assert_eq!(js_positive(Some(12.5)), Some(12.5));
        assert_eq!(js_positive(Some(0.0)), None);
        assert_eq!(js_positive(Some(-1.0)), None);
        assert_eq!(js_positive(Some(f64::INFINITY)), None);
        assert_eq!(js_positive(Some(f64::NAN)), None);
        assert_eq!(js_positive(None), None);
    }
}
