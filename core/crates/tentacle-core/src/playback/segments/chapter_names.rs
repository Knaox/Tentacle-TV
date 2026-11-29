//! Les deux MOTIFS des noms de chapitres, écrits à la main.
//!
//! Le TypeScript (`segmentChapters.ts`) les dit en expressions régulières :
//!
//! ```text
//! intro : /(\bintro\b|\bintroduction\b|\bopening\b|g[ée]n[ée]rique\s+de\s+d[ée]but)/i
//! fin   : /(end\s*credits|end\s*titles|\bcredits?\b|\boutro\b|\bending\b|g[ée]n[ée]rique(?!\s+de\s+d[ée]but))/i
//! ```
//!
//! Le cœur n'embarque pas de moteur d'expressions régulières ; et celui de
//! JavaScript, SANS le drapeau `u`, a ses règles propres, reprises ici :
//! - `/i` ne plie que la casse simple : une lettre ASCII du motif ne répond
//!   qu'à ses deux casses ASCII (ni « ſ », ni « ı », ni le signe Kelvin) ;
//!   `[ée]` répond à e, E, é, É ;
//! - `\b` et les « lettres de mot » sont ASCII : « é » n'est PAS une lettre de
//!   mot (« introé » contient donc le mot « intro ») ;
//! - `\s` : les blancs de JavaScript (`text::is_js_whitespace`).

use crate::text::is_js_whitespace;

/// Lit `pattern` à l'indice `at` et rend l'indice qui le suit. Une lettre du
/// motif répond à ses deux casses ASCII ; un « é » du motif vaut `[ée]`.
fn word(chars: &[char], at: usize, pattern: &str) -> Option<usize> {
    let mut index = at;
    for expected in pattern.chars() {
        let found = *chars.get(index)?;
        let matches = if expected == 'é' {
            matches!(found, 'e' | 'E' | 'é' | 'É')
        } else {
            found.to_ascii_lowercase() == expected
        };
        if !matches {
            return None;
        }
        index += 1;
    }
    Some(index)
}

/// `\s*` : l'indice qui suit les blancs (glouton — aucun motif ne reprend un blanc).
fn spaces(chars: &[char], at: usize) -> usize {
    let run = chars
        .iter()
        .skip(at)
        .take_while(|found| is_js_whitespace(**found))
        .count();
    at + run
}

fn is_word_char(found: Option<&char>) -> bool {
    found.is_some_and(|found| found.is_ascii_alphanumeric() || *found == '_')
}

/// `\b` : une frontière entre une lettre de mot et autre chose (ou un bord).
fn boundary(chars: &[char], at: usize) -> bool {
    let before = at.checked_sub(1).and_then(|index| chars.get(index));
    is_word_char(before) != is_word_char(chars.get(at))
}

/// `\b<pattern>\b`.
fn whole_word(chars: &[char], at: usize, pattern: &str) -> bool {
    boundary(chars, at) && word(chars, at, pattern).is_some_and(|end| boundary(chars, end))
}

/// `\s+de\s+d[ée]but` — la queue de « générique de début », et le regard
/// négatif du motif de fin.
fn of_the_start(chars: &[char], at: usize) -> bool {
    let after = spaces(chars, at);
    if after == at {
        return false;
    }
    let Some(de) = word(chars, after, "de") else {
        return false;
    };
    let next = spaces(chars, de);
    next > de && word(chars, next, "début").is_some()
}

fn intro_at(chars: &[char], at: usize) -> bool {
    whole_word(chars, at, "intro")
        || whole_word(chars, at, "introduction")
        || whole_word(chars, at, "opening")
        || word(chars, at, "générique").is_some_and(|end| of_the_start(chars, end))
}

/// `end\s*<tail>`.
fn end_then(chars: &[char], at: usize, tail: &str) -> bool {
    word(chars, at, "end").is_some_and(|end| word(chars, spaces(chars, end), tail).is_some())
}

/// `\bcredits?\b`.
fn credits_word(chars: &[char], at: usize) -> bool {
    if !boundary(chars, at) {
        return false;
    }
    let Some(end) = word(chars, at, "credit") else {
        return false;
    };
    word(chars, end, "s").is_some_and(|plural| boundary(chars, plural)) || boundary(chars, end)
}

fn outro_at(chars: &[char], at: usize) -> bool {
    end_then(chars, at, "credits")
        || end_then(chars, at, "titles")
        || credits_word(chars, at)
        || whole_word(chars, at, "outro")
        || whole_word(chars, at, "ending")
        || word(chars, at, "générique").is_some_and(|end| !of_the_start(chars, end))
}

fn found_anywhere(name: &str, matches_at: fn(&[char], usize) -> bool) -> bool {
    let chars: Vec<char> = name.chars().collect();
    (0..chars.len()).any(|at| matches_at(&chars, at))
}

/// Le motif d'OUVERTURE. Il se teste en premier : « Opening Credits » ou
/// « Générique de début » contiennent aussi un mot du motif de fin, et un
/// chapitre reconnu comme intro ne peut pas être un générique.
pub(super) fn names_intro(name: &str) -> bool {
    found_anywhere(name, intro_at)
}

/// Le motif de FIN.
pub(super) fn names_outro(name: &str) -> bool {
    found_anywhere(name, outro_at)
}

/// Ce chapitre est-il nommé comme un générique de FIN (« End Credits », « Générique de fin ») ?
pub fn is_credits_chapter_name(name: &str) -> bool {
    !names_intro(name) && names_outro(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opening_is_recognised_before_any_credits_word() {
        for name in [
            "Intro",
            "INTRODUCTION",
            "Opening Credits",
            "Générique de début",
            "generique  de\tDEBUT",
        ] {
            assert!(names_intro(name), "{name}");
            assert!(!is_credits_chapter_name(name), "{name}");
        }
        for name in ["Intros", "Reopening", "Intro_1", "Générique de fin", "Introducción"] {
            assert!(!names_intro(name), "{name}");
        }
    }

    #[test]
    fn end_credits_are_recognised_in_both_languages() {
        for name in [
            "End Credits",
            "endtitles",
            "Credits",
            "credit",
            "Outro",
            "The Ending",
            "Générique",
            "Générique de fin",
            "Weekend credits",
        ] {
            assert!(is_credits_chapter_name(name), "{name}");
        }
        for name in ["credits2", "accredits", "outros", "endings", "Chapitre 3", "", "null"] {
            assert!(!is_credits_chapter_name(name), "{name}");
        }
    }

    #[test]
    fn the_case_folding_and_word_letters_are_those_of_javascript_without_the_u_flag() {
        // « ı » et « İ » ne répondent pas à « i » ; « ſ » ne répond pas à « s ».
        assert!(!names_intro("ıntro") && !names_intro("İntro"));
        assert!(!names_outro("endıng"));
        // « é » et « ſ » ne sont pas des lettres de mot : la frontière tient.
        assert!(names_intro("introé") && names_intro("éintro"));
        assert!(names_outro("creditſ"));
        // U+0085 n'est pas un blanc de JavaScript : « de début » n'est pas reconnu.
        assert!(!names_intro("Générique\u{0085}de début") && names_outro("Générique\u{0085}de début"));
        // Une forme décomposée (e + accent combinant) ne répond pas à `[ée]`.
        assert!(!names_outro("Ge\u{0301}ne\u{0301}rique"));
    }
}
