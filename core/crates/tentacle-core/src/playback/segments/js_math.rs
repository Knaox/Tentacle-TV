//! `Math.max`, `Math.min` et le tri `(a, b) => a - b`, à la manière de JavaScript.
//!
//! Les pendants de Rust ne rendent pas la même chose : `f64::max` AVALE un
//! NaN (JavaScript le propage), `Math.max()` sans argument vaut `-Infinity`,
//! et `sort_by` peut paniquer sur un ordre qui n'est pas total. Les règles des
//! passages comparent des positions venues du réseau : elles passent par ici.

/// `Math.max(a, b)` : NaN se propage, `+0` l'emporte sur `-0`.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a > b {
        a
    } else if b > a || a.is_sign_negative() {
        b
    } else {
        a
    }
}

/// `Math.min(a, b)` : NaN se propage, `-0` l'emporte sur `+0`.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a < b {
        a
    } else if b < a || b.is_sign_negative() {
        b
    } else {
        a
    }
}

/// `Math.max(...values)` : `-Infinity` pour une liste vide.
pub fn js_max_of(values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(f64::NEG_INFINITY, js_max)
}

/// `Math.min(...values)` : `+Infinity` pour une liste vide.
pub fn js_min_of(values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(f64::INFINITY, js_min)
}

/// `list.sort((a, b) => key(a) - key(b))` : tri STABLE, croissant. Un écart
/// nul ou NaN garde l'ordre d'arrivée. Par insertion : les listes de passages
/// tiennent en quelques éléments, et un ordre qui n'est pas total (NaN) ne
/// fait jamais paniquer.
pub fn js_sort_by_number<T>(items: &mut [T], key: impl Fn(&T) -> f64) {
    for index in 1..items.len() {
        let mut slot = index;
        while slot > 0 && key(&items[slot - 1]) - key(&items[slot]) > 0.0 {
            items.swap(slot - 1, slot);
            slot -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_and_min_propagate_nan_where_rust_swallows_it() {
        assert!(js_max(0.0, f64::NAN).is_nan());
        assert!(js_min(f64::NAN, 3.0).is_nan());
        assert_eq!(0.0_f64.max(f64::NAN), 0.0);
        assert_eq!(js_max(2.0, 5.0), 5.0);
        assert_eq!(js_min(2.0, 5.0), 2.0);
        assert_eq!(js_max(f64::NEG_INFINITY, -1.0), -1.0);
    }

    #[test]
    fn signed_zeros_follow_ecmascript() {
        assert!(js_max(-0.0, 0.0).is_sign_positive());
        assert!(js_max(0.0, -0.0).is_sign_positive());
        assert!(js_max(-0.0, -0.0).is_sign_negative());
        assert!(js_min(0.0, -0.0).is_sign_negative());
        assert!(js_min(-0.0, 0.0).is_sign_negative());
        assert!(js_min(0.0, 0.0).is_sign_positive());
    }

    #[test]
    fn an_empty_spread_gives_the_identity_of_javascript() {
        assert_eq!(js_max_of([]), f64::NEG_INFINITY);
        assert_eq!(js_min_of([]), f64::INFINITY);
        assert_eq!(js_max_of([3.0, 9.0, 4.0]), 9.0);
        assert_eq!(js_min_of([3.0, 9.0, 4.0]), 3.0);
        assert!(js_max_of([3.0, f64::NAN, 4.0]).is_nan());
    }

    #[test]
    fn the_sort_is_stable_and_never_panics() {
        let mut pairs = [(3.0, 'a'), (1.0, 'b'), (3.0, 'c'), (1.0, 'd'), (2.0, 'e')];
        js_sort_by_number(&mut pairs, |pair| pair.0);
        assert_eq!(pairs.map(|pair| pair.1), ['b', 'd', 'e', 'a', 'c']);
        let mut odd = [2.0, f64::NAN, 1.0];
        js_sort_by_number(&mut odd, |value| *value);
        assert_eq!(odd.len(), 3);
    }
}
