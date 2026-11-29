//! Les nombres à la manière de JavaScript.
//!
//! Le moteur d'avant est en TypeScript : pour qu'une règle portée rende
//! EXACTEMENT la même chose, `Math.round` et `toFixed` doivent arrondir comme
//! ceux de JavaScript, pas comme ceux de Rust. (Le pendant, pour les nombres,
//! de `crate::text` — à y réunir si le socle le souhaite.)

/// `Math.round` : au plus proche, la moitié vers +∞ (`2.5` → 3, `-2.5` → -2).
pub fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    // `value - floor` est exact pour un flottant : pas de `value + 0.5`, qui
    // arrondirait 0.49999999999999994 à 1.
    if value - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// `Number.prototype.toFixed(1)` pour un nombre fini de grandeur ordinaire.
///
/// JavaScript arrondit la valeur EXACTE du flottant au plus proche, et à
/// égalité prend le plus grand (`(8.25).toFixed(1)` → « 8.3 ») ; Rust prend
/// le pair (« 8.2 »). L'égalité exacte à une décimale n'arrive que pour
/// `x.25` et `x.75` : elle est traitée à part.
pub fn js_to_fixed_1(value: f64) -> String {
    let magnitude = value.abs();
    let quarters = magnitude * 4.0;
    let tie = quarters.fract() == 0.0 && (magnitude * 2.0).fract() != 0.0;
    let digits = if tie {
        // `x.25` → `x.3`, `x.75` → `(x+1).8`… : le dixième supérieur, exact.
        format!("{:.1}", (magnitude * 10.0).ceil() / 10.0)
    } else {
        format!("{magnitude:.1}")
    };
    // `(-0.04).toFixed(1)` rend « -0.0 » : le signe suit le nombre, pas le résultat.
    if value < 0.0 { format!("-{digits}") } else { digits }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_takes_the_half_up() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(10.4), 10.0);
        assert_eq!(js_round(0.499_999_999_999_999_94), 0.0);
        assert_eq!(js_round(-0.2), 0.0);
    }

    #[test]
    fn to_fixed_rounds_an_exact_tie_up() {
        assert_eq!(js_to_fixed_1(8.25), "8.3");
        assert_eq!(js_to_fixed_1(8.75), "8.8");
        assert_eq!(js_to_fixed_1(7.538), "7.5");
        assert_eq!(js_to_fixed_1(8.0), "8.0");
        assert_eq!(js_to_fixed_1(8.15), "8.2");
        assert_eq!(js_to_fixed_1(9.95), "9.9");
        assert_eq!(js_to_fixed_1(-0.25), "-0.3");
    }
}
