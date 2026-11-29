//! Les CLASSES DE CARACTÈRES des expressions de JavaScript que recopie `pattern.rs` (drapeaux `iu`) : `\p{L}`,
//! `[\p{L}\p{N}]`, `\s`, `.` sans `s`, et le repli de casse simple de `i`.

use unicode_normalization::char::is_combining_mark;

/// `\p{L}` : une lettre (alphabétique, ni marque ni chiffre-lettre comme « Ⅻ »).
pub(super) fn is_letter(c: char) -> bool {
    c.is_alphabetic() && !is_combining_mark(c) && !c.is_numeric()
}

/// `[\p{L}\p{N}]`.
pub(super) fn letter_or_digit(c: char) -> bool {
    c.is_numeric() || is_letter(c)
}

/// `\s` de JavaScript (ses blancs et ses fins de ligne — pas tout à fait le `White_Space` de Rust).
pub(super) fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// `.` sans le drapeau `s` : tout sauf une fin de ligne.
pub(super) fn not_line_end(c: char) -> bool {
    !matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// La casse mise de côté comme le fait `iu` (repli simple : « K » de Kelvin vaut « k », « ſ » vaut « s »).
pub(super) fn fold(c: char) -> char {
    if c == '\u{17f}' {
        return 's';
    }
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}
