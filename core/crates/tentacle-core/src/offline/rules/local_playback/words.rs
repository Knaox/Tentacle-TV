//! Ce que les gabarits de titres de pistes demandent à une expression
//! régulière de JavaScript (sans le drapeau `u`) : la frontière de mot `\b`,
//! un littéral sans égard à la casse, les blancs `\s`.

use crate::text::is_js_whitespace;

/// Un caractère de mot au sens de `\w` : lettres ASCII, chiffres, `_`.
pub(super) fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `\b` à la position `at` : un caractère de mot d'un côté, pas de l'autre.
pub(super) fn boundary(chars: &[char], at: usize) -> bool {
    let word_at = |index: Option<usize>| index.and_then(|index| chars.get(index)).is_some_and(|c| is_word(*c));
    word_at(at.checked_sub(1)) != word_at(Some(at))
}

/// La forme canonique d'un caractère sous le drapeau `i` : sa majuscule, si
/// elle tient en un caractère — et jamais une lettre ASCII pour un caractère
/// qui n'en est pas une (« ſ » ne vaut pas « s », « K » kelvin ne vaut pas « k »).
pub(super) fn canonical(c: char) -> char {
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(single), None) if c.is_ascii() || !single.is_ascii() => single,
        _ => c,
    }
}

/// Le littéral commence-t-il à `at`, sans égard à la casse ? Rend la position qui le suit.
pub(super) fn literal_at(chars: &[char], at: usize, literal: &str) -> Option<usize> {
    let mut end = at;
    for expected in literal.chars() {
        if canonical(*chars.get(end)?) != canonical(expected) {
            return None;
        }
        end += 1;
    }
    Some(end)
}

/// Un séparateur de titre : `[\s,;/·—-]`.
pub(super) fn is_separator(c: char) -> bool {
    is_js_whitespace(c) || matches!(c, ',' | ';' | '/' | '·' | '—' | '-')
}

/// Le premier mot ENTIER (`\b…\b`) de la liste, chacun avec son « s » facultatif.
pub(super) fn has_whole_word(text: &str, stems: &[&str]) -> bool {
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len()).any(|at| {
        boundary(&chars, at)
            && stems.iter().any(|stem| {
                literal_at(&chars, at, stem).is_some_and(|end| {
                    literal_at(&chars, end, "s").is_some_and(|plural| boundary(&chars, plural)) || boundary(&chars, end)
                })
            })
    })
}
