//! `String.prototype.normalize("NFD")` — la décomposition canonique d'Unicode,
//! par le crate `unicode-normalization` (ordre canonique des marques compris).

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::decompose_canonical;

/// Écrit dans `out` la décomposition canonique de `c`.
pub fn push_nfd(c: char, out: &mut String) {
    decompose_canonical(c, |part| out.push(part));
}

/// `value.normalize("NFD")`.
pub fn nfd(value: &str) -> String {
    value.nfd().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_split_into_their_base_and_marks() {
        assert_eq!(nfd("Élysée"), "E\u{301}lyse\u{301}e");
        assert_eq!(nfd("ǖ"), "u\u{308}\u{304}");
        assert_eq!(nfd("한"), "\u{1112}\u{1161}\u{11AB}");
        assert_eq!(nfd("가"), "\u{1100}\u{1161}");
        assert_eq!(nfd("日本 abc"), "日本 abc");
        assert_eq!(nfd("\u{37E}"), ";");
        // L'ordre canonique des marques est refait : le point souscrit passe avant l'accent.
        assert_eq!(nfd("x\u{301}\u{323}"), "x\u{323}\u{301}");
    }
}
