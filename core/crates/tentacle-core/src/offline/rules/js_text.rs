//! Les CHAÎNES à la manière de JavaScript — ce que `text.rs` (axe 1) n'a pas.

use std::cmp::Ordering;

/// L'ordre de `<` entre deux chaînes, et de `Array.prototype.sort()` sans
/// comparateur : par unités UTF-16 — pas par points de code (ni par octets
/// UTF-8, qui rangent U+FFFF avant un caractère hors du plan de base).
pub fn js_string_cmp(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_compare_by_utf16_units() {
        assert_eq!(js_string_cmp("a", "b"), Ordering::Less);
        assert_eq!(js_string_cmp("abc", "ab"), Ordering::Greater);
        assert_eq!(js_string_cmp("Z", "a"), Ordering::Less);
        // U+1F600 s'écrit D83D DE00 : avant U+FFFD en UTF-16, après en points de code.
        assert_eq!(js_string_cmp("\u{1F600}", "\u{FFFD}"), Ordering::Less);
        assert_eq!("\u{1F600}".cmp("\u{FFFD}"), Ordering::Greater);
    }
}
