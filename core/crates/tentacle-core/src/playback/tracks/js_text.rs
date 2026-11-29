//! Ce que les expressions régulières des règles d'origine cherchent dans un
//! titre de piste ou un sous-titre, écrit à la main (le cœur n'embarque pas de
//! moteur d'expressions régulières), fidèle à ECMAScript SANS le drapeau `u`
//! (vérifié sur les 65 536 unités UTF-16, Node 24) :
//! - `\w`, et ce que sépare `\b` : `[A-Za-z0-9_]`, rien d'autre — « é » n'est
//!   pas une lettre de mot ;
//! - `\d` : `[0-9]` ;
//! - `\s` : les blancs de JavaScript (`text::is_js_whitespace`), U+00A0 et
//!   U+FEFF compris ;
//! - le drapeau `i` : une lettre ASCII du motif ne répond qu'à ses deux casses
//!   ASCII (ni « ſ », ni « ı », ni le signe Kelvin).

/// Un caractère « de mot » (`\w`).
pub(super) fn is_word_char(found: char) -> bool {
    found.is_ascii_alphanumeric() || found == '_'
}

/// Le caractère à cette place est-il « de mot » ? Hors du texte : non.
pub(super) fn word_at(chars: &[char], index: Option<usize>) -> bool {
    index
        .and_then(|index| chars.get(index))
        .is_some_and(|found| is_word_char(*found))
}

/// Lit `pattern` (ASCII, en minuscules) à l'indice `at`, sans égard à la casse
/// ASCII, et rend l'indice qui le suit.
pub(super) fn ascii_at(chars: &[char], at: usize, pattern: &str) -> Option<usize> {
    let mut index = at;
    for expected in pattern.chars() {
        if chars.get(index)?.to_ascii_lowercase() != expected {
            return None;
        }
        index += 1;
    }
    Some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_character_is_ascii_only() {
        assert!(is_word_char('a') && is_word_char('Z') && is_word_char('7') && is_word_char('_'));
        assert!(!is_word_char('é') && !is_word_char('-') && !is_word_char(' ') && !is_word_char('\u{17F}'));
        let chars: Vec<char> = "aé".chars().collect();
        assert!(word_at(&chars, Some(0)));
        assert!(!word_at(&chars, Some(1)) && !word_at(&chars, Some(2)) && !word_at(&chars, None));
    }

    #[test]
    fn the_case_flag_only_folds_ascii_letters() {
        let chars: Vec<char> = "FoRcé".chars().collect();
        assert_eq!(ascii_at(&chars, 0, "forc"), Some(4));
        assert_eq!(ascii_at(&chars, 1, "orc"), Some(4));
        assert_eq!(ascii_at(&chars, 0, "force"), None);
        assert_eq!(ascii_at(&chars, 3, "ce"), None);
        // « K » kelvin n'est pas un « k », « ſ » n'est pas un « s ».
        let odd: Vec<char> = "\u{212A}\u{17F}".chars().collect();
        assert_eq!(ascii_at(&odd, 0, "k"), None);
        assert_eq!(ascii_at(&odd, 1, "s"), None);
    }
}
