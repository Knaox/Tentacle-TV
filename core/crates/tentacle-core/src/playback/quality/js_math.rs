//! `Math.min` et `Math.max` à la manière de JavaScript.
//!
//! Deux écarts avec `f64::min` / `f64::max` : un NaN l'EMPORTE (Rust
//! l'ignore), et les zéros signés sont ordonnés (`-0 < +0`).

/// `Math.min(a, b)`.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() { a } else { b };
    }
    if a < b { a } else { b }
}

/// `Math.max(a, b)`.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() { b } else { a };
    }
    if a > b { a } else { b }
}

/// `value && value > 0 ? value : null` — un nombre connu ET positif.
pub fn positive(value: Option<f64>) -> Option<f64> {
    value.filter(|number| *number > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nan_wins_and_signed_zeros_are_ordered() {
        assert!(js_min(f64::NAN, 1.0).is_nan());
        assert!(js_max(1.0, f64::NAN).is_nan());
        assert!(js_min(0.0, -0.0).is_sign_negative());
        assert!(js_min(-0.0, 0.0).is_sign_negative());
        assert!(js_max(-0.0, 0.0).is_sign_positive());
        assert!(js_max(0.0, -0.0).is_sign_positive());
        assert_eq!(js_min(3.0, f64::INFINITY), 3.0);
        assert_eq!(js_max(-1.0, 0.0), 0.0);
    }

    #[test]
    fn positive_keeps_only_a_known_number_above_zero() {
        assert_eq!(positive(Some(8_000_000.0)), Some(8_000_000.0));
        assert_eq!(positive(Some(0.0)), None);
        assert_eq!(positive(Some(-1.0)), None);
        assert_eq!(positive(Some(f64::NAN)), None);
        assert_eq!(positive(None), None);
    }
}
