//! UN GRAND NOMBRE se lit par groupes de trois : « 20 000 », « 20,000 » (`toLocaleString()` d'un entier).
use super::{Lang, current_lang};

/// `value` dans la langue courante.
pub fn number(value: u64) -> String {
    grouped(value, current_lang())
}

fn grouped(value: u64, lang: Lang) -> String {
    let digits = value.to_string();
    // L'espace fine insécable du français : le nombre ne se coupe pas en bout de ligne.
    let separator = match lang {
        Lang::Fr => '\u{202f}',
        Lang::En => ',',
    };
    let mut out = String::with_capacity(digits.len() + digits.len());
    for (rank, digit) in digits.chars().enumerate() {
        if rank > 0 && (digits.len() - rank).is_multiple_of(3) {
            out.push(separator);
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_are_set_apart_in_both_languages() {
        assert_eq!(grouped(20_000, Lang::Fr), "20\u{202f}000");
        assert_eq!(grouped(1_234_567, Lang::En), "1,234,567");
        assert_eq!(
            (grouped(0, Lang::Fr), grouped(999, Lang::En)),
            ("0".into(), "999".into())
        );
    }
}
