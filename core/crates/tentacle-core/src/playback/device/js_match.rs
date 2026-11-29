//! Les expressions régulières des règles d'origine, écrites à la main (le
//! cœur n'embarque pas de moteur d'expressions) À LA MANIÈRE DE JAVASCRIPT :
//! le drapeau `/i` sans `/u` ne rapproche que les lettres ASCII (un « ſ » ou
//! un « K » kelvin ne valent ni « s » ni « k »), et `\b` est une frontière de
//! mot ASCII (`[A-Za-z0-9_]`) — toute lettre accentuée est un séparateur.

/// Un « caractère de mot » de `\b` : lettre ou chiffre ASCII, ou `_`.
fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `/needle/i.test(text)` pour une aiguille ASCII en minuscules.
pub fn contains_ignore_ascii_case(text: &str, needle: &str) -> bool {
    text.to_ascii_lowercase().contains(needle)
}

/// `/\bword\b/i.test(text)` pour un mot ASCII en minuscules : le mot, sans
/// caractère de mot collé avant ni après.
pub fn contains_word_ignore_ascii_case(text: &str, word: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    lowered.match_indices(word).any(|(start, found)| {
        let before = lowered[..start].chars().next_back();
        let after = lowered[start + found.len()..].chars().next();
        !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_case_flag_only_folds_ascii_letters() {
        assert!(contains_ignore_ascii_case("Dolby ATMOS", "atmos"));
        assert!(contains_ignore_ascii_case("E-AC3 JOC", "joc"));
        // « ſ » (s long) se met en « S » en majuscules, mais `/i` sans `/u` ne le rapproche pas.
        assert!(!contains_ignore_ascii_case("atmoſ", "atmos"));
        // « K » kelvin n'est pas un « k ».
        assert!(!contains_ignore_ascii_case("\u{212A}", "k"));
    }

    #[test]
    fn a_word_boundary_is_an_ascii_word_boundary() {
        assert!(contains_word_ignore_ascii_case("DTS-HD MA", "ma"));
        assert!(contains_word_ignore_ascii_case("(Ma)", "ma"));
        assert!(contains_word_ignore_ascii_case("éma", "ma"));
        assert!(contains_word_ignore_ascii_case("maé", "ma"));
        assert!(!contains_word_ignore_ascii_case("Mama", "ma"));
        assert!(!contains_word_ignore_ascii_case("ma_7", "ma"));
        assert!(!contains_word_ignore_ascii_case("5ma", "ma"));
        // Le second « ma » est seul : le premier, collé, ne l'empêche pas.
        assert!(contains_word_ignore_ascii_case("mama ma", "ma"));
        assert!(!contains_word_ignore_ascii_case("", "ma"));
    }
}
