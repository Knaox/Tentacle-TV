//! Ce que les expressions régulières des règles d'origine cherchent dans un
//! message d'erreur, écrit à la main (le cœur n'embarque pas de moteur
//! d'expressions régulières), fidèle à ECMAScript SANS le drapeau `u` :
//! - `\w` : `[A-Za-z0-9_]`, rien d'autre — un caractère non ASCII n'est
//!   jamais « de mot » ;
//! - `\b` : la frontière entre un caractère de mot et un qui ne l'est pas
//!   (le début et la fin du texte comptent pour « pas de mot ») ;
//! - le drapeau `i` : une lettre ASCII du motif ne rejoint que cette lettre
//!   ASCII, majuscule ou minuscule (« ſ » ou « K » kelvin n'y entrent pas).
//!
//! Tout se lit en OCTETS : un motif ASCII ne peut pas commencer au milieu
//! d'un caractère UTF-8, dont les octets de suite sont tous ≥ 0x80.

/// Un caractère « de mot » (`\w`).
pub fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// L'octet à cette place est-il « de mot » ? Hors du texte : non.
fn word_at(text: &[u8], index: Option<usize>) -> bool {
    index
        .and_then(|index| text.get(index))
        .is_some_and(|byte| is_word_byte(*byte))
}

/// Les places où `needle` (ASCII) paraît dans `text`, sans égard à la casse ASCII.
fn occurrences<'a>(text: &'a [u8], needle: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    text.windows(needle.len().max(1))
        .enumerate()
        .filter(move |(_, window)| window.eq_ignore_ascii_case(needle))
        .map(|(start, _)| start)
}

/// `/needle/i.test(text)`.
pub fn contains_ignore_case(text: &str, needle: &str) -> bool {
    occurrences(text.as_bytes(), needle.as_bytes()).next().is_some()
}

/// `/needle\b/i.test(text)` — `needle` finit par un caractère de mot : ce qui
/// le suit n'en est pas un.
pub fn contains_before_boundary(text: &str, needle: &str) -> bool {
    let text = text.as_bytes();
    occurrences(text, needle.as_bytes()).any(|start| !word_at(text, Some(start + needle.len())))
}

/// `/\bneedle\b/i.test(text)` — `needle` commence et finit par un caractère de mot.
pub fn contains_whole_word(text: &str, needle: &str) -> bool {
    let text = text.as_bytes();
    occurrences(text, needle.as_bytes())
        .any(|start| !word_at(text, start.checked_sub(1)) && !word_at(text, Some(start + needle.len())))
}

/// `text.match(/-\d{4,6}\b/g)` lu en nombres : un tiret suivi de quatre à six
/// chiffres, puis d'autre chose qu'un caractère de mot. Sept chiffres, ou une
/// lettre collée, ne sont pas un code.
pub fn negative_codes(text: &str) -> Vec<f64> {
    let bytes = text.as_bytes();
    let mut codes = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'-' {
            index += 1;
            continue;
        }
        let digits = bytes[index + 1..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let end = index + 1 + digits;
        if (4..=6).contains(&digits) && !word_at(bytes, Some(end)) {
            let value = bytes[index + 1..end]
                .iter()
                .fold(0.0, |total, digit| total * 10.0 + f64::from(digit - b'0'));
            codes.push(-value);
        }
        // Chiffres consommés ou non, la recherche reprend après eux : aucun
        // tiret ne s'y trouve.
        index = end;
    }
    codes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_search_ignores_ascii_case_only() {
        assert!(contains_ignore_case("Could not open: Cannot Decode", "decode"));
        assert!(contains_ignore_case("FORMAT", "format"));
        assert!(!contains_ignore_case("forma", "format"));
        assert!(!contains_ignore_case("", "format"));
        // « ſ » (s long) n'est pas un « s » pour le drapeau `i` sans `u`.
        assert!(!contains_ignore_case("unſupported codeſ", "codes"));
    }

    #[test]
    fn a_boundary_follows_the_code_or_surrounds_the_words() {
        assert!(contains_before_boundary("error -12889.)", "-12889"));
        assert!(contains_before_boundary("error -12889", "-12889"));
        assert!(!contains_before_boundary("error -128890", "-12889"));
        assert!(!contains_before_boundary("error -12889_x", "-12889"));
        // Un caractère non ASCII n'est pas « de mot » : la frontière tient.
        assert!(contains_before_boundary("error -12889é", "-12889"));
        assert!(contains_whole_word("The request Timed Out.", "timed out"));
        assert!(!contains_whole_word("untimed out", "timed out"));
        assert!(!contains_whole_word("timed outage", "timed out"));
        assert!(contains_whole_word("étimed out", "timed out"));
    }

    #[test]
    fn codes_are_a_dash_and_four_to_six_digits_then_a_boundary() {
        assert_eq!(negative_codes("An unknown error occurred (-66681)"), [-66681.0]);
        assert_eq!(
            negative_codes("-1004 puis -11800, et -123456."),
            [-1004.0, -11800.0, -123_456.0]
        );
        assert_eq!(negative_codes("-1234-5678"), [-1234.0, -5678.0]);
        assert!(negative_codes("port 66681 refused").is_empty());
        assert!(negative_codes("-123 -1234567 -1234a -1234_").is_empty());
        assert!(negative_codes("--").is_empty());
    }
}
