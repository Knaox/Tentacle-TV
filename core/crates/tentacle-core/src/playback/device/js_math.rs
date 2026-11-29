//! `Math.max` et `Math.min` à la manière de JavaScript : un NaN l'emporte
//! toujours (là où `f64::max` l'ignore), et `+0` est plus grand que `-0`.

/// `Math.max(a, b)`.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() && b.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    if a > b { a } else { b }
}

/// `Math.min(a, b)`.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() || b.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    if a < b { a } else { b }
}

/// `Math.max(...values)` ; aucune valeur : `-Infinity`.
pub fn js_max_of(values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(f64::NEG_INFINITY, js_max)
}

/// `Math.min(...values)` ; aucune valeur : `Infinity`.
pub fn js_min_of(values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(f64::INFINITY, js_min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nan_always_wins() {
        assert!(js_max(f64::NAN, 3.0).is_nan());
        assert!(js_min(3.0, f64::NAN).is_nan());
        assert!(js_max_of([1.0, f64::NAN, 2.0]).is_nan());
        assert!(js_min_of([1.0, f64::NAN, 2.0]).is_nan());
    }

    #[test]
    fn the_extremes_are_those_of_javascript() {
        assert_eq!(js_max_of([1080.0, 2160.0, 720.0]), 2160.0);
        assert_eq!(js_min_of([6.0, 2.0, 8.0]), 2.0);
        assert_eq!(js_min_of([]), f64::INFINITY);
        assert_eq!(js_max_of([]), f64::NEG_INFINITY);
        assert!(js_max(-0.0, 0.0).is_sign_positive());
        assert!(js_min(0.0, -0.0).is_sign_negative());
    }
}
