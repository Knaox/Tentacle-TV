//! Ce que dit le TITRE d'une piste de sous-titres : forcée, « signs & songs ».
//!
//! Les deux motifs de `preferences.ts` et de `trackChoice.ts` (shared), écrits
//! à la main, à la manière de JavaScript sans le drapeau `u` (`js_text`) :
//!
//! ```text
//! forcée : /\bforc(ed|é)e?s?(?![a-z0-9_à-öø-ÿ])/i
//! signs  : /\b(signs?|songs?)\b/i
//! ```
//!
//! `IsForced` manque parfois aux flux de Jellyfin, et Jellyfin 12 nomme les
//! pistes dans la langue de la requête : « Forcé » en fin de mot doit valoir
//! « Forced », sans que « forcément » ne s'y trompe.

use super::js_text::{ascii_at, word_at};

/// Ce que le regard négatif du motif refuse après « forcé » : une lettre de
/// mot, ou une lettre accentuée du Latin-1. Sous `/i`, la classe `[à-öø-ÿ]`
/// prend aussi les majuscules (À-Ö, Ø-Þ) et « Ÿ », la majuscule de « ÿ » —
/// mais ni « ß », ni « × », ni « ÷ ».
fn continues_the_word(found: char) -> bool {
    found.is_ascii_alphanumeric()
        || found == '_'
        || matches!(
            found,
            '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{DE}' | '\u{E0}'..='\u{F6}' | '\u{F8}'..='\u{FF}' | '\u{178}'
        )
}

/// Le motif « forcée » se lit-il à cette place ?
fn forced_at(chars: &[char], start: usize) -> bool {
    // `\b` : « f » est une lettre de mot, ce qui la précède ne l'est pas.
    if word_at(chars, start.checked_sub(1)) {
        return false;
    }
    let Some(stem) = ascii_at(chars, start, "forc") else {
        return false;
    };
    // `(ed|é)` : sous `/i`, « é » répond aussi à « É ».
    let ending = match ascii_at(chars, stem, "ed") {
        Some(end) => end,
        None if matches!(chars.get(stem), Some('é' | 'É')) => stem + 1,
        None => return false,
    };
    // `e?s?` gloutons, avec retour arrière : chaque découpe possible s'essaie.
    let optional = |at: usize, letter: &str| ascii_at(chars, at, letter).unwrap_or(at);
    let free = |at: usize| !chars.get(at).is_some_and(|found| continues_the_word(*found));
    [optional(ending, "e"), ending]
        .into_iter()
        .any(|after_e| free(optional(after_e, "s")) || free(after_e))
}

/// `/\bforc(ed|é)e?s?(?![a-z0-9_à-öø-ÿ])/i.test(title)`.
pub fn title_says_forced(title: &str) -> bool {
    let chars: Vec<char> = title.chars().collect();
    (0..chars.len()).any(|start| forced_at(&chars, start))
}

/// Le motif « signs » se lit-il à cette place ? `sign` ou `song`, un « s »
/// facultatif, puis autre chose qu'une lettre de mot.
fn signs_at(chars: &[char], start: usize) -> bool {
    if word_at(chars, start.checked_sub(1)) {
        return false;
    }
    let Some(end) = ascii_at(chars, start, "sign").or_else(|| ascii_at(chars, start, "song")) else {
        return false;
    };
    let plural = ascii_at(chars, end, "s").unwrap_or(end);
    !word_at(chars, Some(plural)) || !word_at(chars, Some(end))
}

/// `/\b(signs?|songs?)\b/i.test(title)`.
pub fn title_says_signs(title: &str) -> bool {
    let chars: Vec<char> = title.chars().collect();
    (0..chars.len()).any(|start| signs_at(&chars, start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forced_is_read_in_english_and_in_french() {
        for title in [
            "Forced",
            "English (Forced)",
            "FORCED",
            "Forcé",
            "Français - Forcé - SUBRIP",
            "forcée",
            "Forcés",
            "FORCÉES",
            "forcede",
            "forceds",
            "forcedes",
            "éforced",
            "forced-fr",
        ] {
            assert!(title_says_forced(title), "{title:?}");
        }
    }

    #[test]
    fn a_longer_word_is_not_forced() {
        for title in [
            "",
            "Pas forcément utile",
            "renforcé",
            "Forcedx",
            "forced_",
            "forced1",
            "forcéé",
            "forcedÿ",
            "forced\u{178}",
            "force",
            "forcee",
            "forcedse",
            "Enforced",
            "forc\u{65}\u{301}",
        ] {
            assert!(!title_says_forced(title), "{title:?}");
        }
        // « ß », « × » et « ÷ » ne sont pas dans la classe du regard négatif.
        for title in ["forcedß", "forced×", "forced÷", "forcé\u{212A}"] {
            assert!(title_says_forced(title), "{title:?}");
        }
    }

    #[test]
    fn signs_and_songs_are_whole_words() {
        for title in ["Signs & Songs", "signs", "SONG", "Sign/Song", "é-songs", "songs.fr"] {
            assert!(title_says_signs(title), "{title:?}");
        }
        for title in [
            "",
            "Design",
            "Signsx",
            "songs_",
            "Signature",
            "asong",
            "signss",
            "si gn",
        ] {
            assert!(!title_says_signs(title), "{title:?}");
        }
    }
}
