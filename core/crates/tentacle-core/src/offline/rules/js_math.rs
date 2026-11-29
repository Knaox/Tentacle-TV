//! Les petites règles de nombres de JavaScript : `Math.max` et `Math.min` (un
//! NaN l'emporte, là où `f64::max` et `f64::min` l'ignoreraient), et
//! l'égalité des clés d'une `Map`.

/// `Math.max(a, b)`.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

/// `Math.min(a, b)`.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

/// L'égalité des clés d'une `Map` et des éléments d'un `Set` de JavaScript
/// (`SameValueZero`) : NaN vaut NaN, +0 vaut −0.
pub fn js_same_value_zero(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nan_wins() {
        assert!(js_max(f64::NAN, 1.0).is_nan() && js_min(1.0, f64::NAN).is_nan());
        assert_eq!((js_max(1.0, 2.0), js_min(1.0, 2.0)), (2.0, 1.0));
        assert!(js_same_value_zero(f64::NAN, f64::NAN) && js_same_value_zero(0.0, -0.0));
    }
}
