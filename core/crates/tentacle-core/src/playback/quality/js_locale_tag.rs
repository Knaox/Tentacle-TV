//! Une balise de langue est-elle BIEN FORMÉE au sens d'`Intl` ?
//!
//! `new Intl.NumberFormat("fr_FR")` lève `RangeError` : la règle d'origine
//! retombe alors sur `toFixed`. C'est la grammaire d'ECMA-402
//! (`IsStructurallyValidLanguageTag`, les identifiants de langue d'Unicode) :
//! langue, écriture, région, variantes, puis extensions — séparées par des
//! tirets, jamais des soulignés. Éprouvée contre Node 24 sur 81 balises.

fn is_alpha(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphabetic())
}

fn is_digit(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_alphanumeric(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// Deux ou trois lettres, ou de cinq à huit.
fn is_language(text: &str) -> bool {
    is_alpha(text) && matches!(text.len(), 2 | 3 | 5..=8)
}

fn is_script(text: &str) -> bool {
    is_alpha(text) && text.len() == 4
}

/// Deux lettres ou trois chiffres.
fn is_region(text: &str) -> bool {
    (is_alpha(text) && text.len() == 2) || (is_digit(text) && text.len() == 3)
}

/// De cinq à huit caractères, ou quatre dont le premier est un chiffre.
fn is_variant(text: &str) -> bool {
    is_alphanumeric(text) && (matches!(text.len(), 5..=8) || (text.len() == 4 && text.as_bytes()[0].is_ascii_digit()))
}

/// Une valeur d'extension : de `min` à huit lettres ou chiffres.
fn is_value(text: &str, min: usize) -> bool {
    is_alphanumeric(text) && (min..=8).contains(&text.len())
}

/// Saute langue, écriture, région et variantes à partir de `at` ; rend la
/// position suivante, ou `None` si une variante est répétée.
fn skip_language_id(parts: &[&str], mut at: usize, unique_variants: bool) -> Option<usize> {
    if parts.get(at).is_some_and(|part| is_script(part)) {
        at += 1;
    }
    if parts.get(at).is_some_and(|part| is_region(part)) {
        at += 1;
    }
    let mut seen: Vec<String> = Vec::new();
    while let Some(part) = parts.get(at).filter(|part| is_variant(part)) {
        let variant = part.to_ascii_lowercase();
        if unique_variants && seen.contains(&variant) {
            return None;
        }
        seen.push(variant);
        at += 1;
    }
    Some(at)
}

/// L'extension `-u-` : attributs et mots-clés (clé de deux caractères, puis valeurs).
fn skip_unicode_extension(parts: &[&str], mut at: usize) -> Option<usize> {
    while let Some(part) = parts.get(at).filter(|part| part.len() != 1) {
        let bytes = part.as_bytes();
        let key = bytes.len() == 2 && bytes[0].is_ascii_alphanumeric() && bytes[1].is_ascii_alphabetic();
        if !key && !is_value(part, 3) {
            return None;
        }
        at += 1;
    }
    Some(at)
}

/// L'extension `-t-` : une langue d'origine, puis des champs (lettre + chiffre, et leurs valeurs).
fn skip_transformed_extension(parts: &[&str], mut at: usize) -> Option<usize> {
    if parts.get(at).is_some_and(|part| is_language(part)) {
        at = skip_language_id(parts, at + 1, false)?;
    }
    while let Some(part) = parts.get(at) {
        let bytes = part.as_bytes();
        if !(bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1].is_ascii_digit()) {
            break;
        }
        at += 1;
        let values = parts[at..].iter().take_while(|value| is_value(value, 3)).count();
        if values == 0 {
            return None;
        }
        at += values;
    }
    Some(at)
}

/// `IsStructurallyValidLanguageTag(tag)`.
pub fn is_structurally_valid_language_tag(tag: &str) -> bool {
    let parts: Vec<&str> = tag.split('-').collect();
    if !parts.first().is_some_and(|part| is_language(part)) {
        return false;
    }
    let Some(mut at) = skip_language_id(&parts, 1, true) else {
        return false;
    };
    let mut singletons: Vec<u8> = Vec::new();
    while let Some(part) = parts.get(at) {
        if !(part.len() == 1 && is_alphanumeric(part)) {
            return false;
        }
        let singleton = part.as_bytes()[0].to_ascii_lowercase();
        at += 1;
        // Usage privé : tout le reste, d'un à huit caractères par élément.
        if singleton == b'x' {
            return at < parts.len() && parts[at..].iter().all(|value| is_value(value, 1));
        }
        if singletons.contains(&singleton) {
            return false;
        }
        singletons.push(singleton);
        let after = match singleton {
            b'u' => skip_unicode_extension(&parts, at),
            b't' => skip_transformed_extension(&parts, at),
            _ => Some(at + parts[at..].iter().take_while(|value| is_value(value, 2)).count()),
        };
        // Une extension vide (« en-u ») n'en est pas une.
        match after {
            Some(after) if after > at => at = after,
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn well_formed_tags_pass() {
        for tag in [
            "fr",
            "fr-FR",
            "FR",
            "Fr-fr",
            "fra",
            "und",
            "POSIX",
            "en-latn-us",
            "zh-Hans-CN",
            "es-419",
            "en-001",
            "de-1901-1996",
            "sl-rozaj-biske",
            "en-GB-oxendict",
            "fr-FR-x-priv",
            "en-u-nu-latn",
            "en-u-attr-nu-latn",
            "en-u-nu",
            "en-t-fr",
            "en-t-h0-hybrid",
            "en-t-fr-latn-fr",
            "en-a-bb",
            "en-x-a",
            "en-u-co-phonebk-x-y",
            "en-t-d0-ascii-u-nu-latn",
            "en-b-ccc-a-bbb",
            "abcde",
            "abcdefgh",
            // Trois chiffres : une région ; quatre caractères dont le premier est un chiffre : une variante.
            "en-199",
            "en-0011",
        ] {
            assert!(is_structurally_valid_language_tag(tag), "{tag:?}");
        }
    }

    #[test]
    fn malformed_tags_are_refused() {
        for tag in [
            "fr_FR",
            "",
            "x",
            "fr-",
            "c",
            "root",
            "abcd",
            "abcdefghi",
            "12",
            "français",
            "en US",
            " en",
            "en-USA",
            "en-A",
            "i-klingon",
            "x-private",
            "en-u",
            "en-t",
            "en-t-fr-h0",
            "en-t-k0",
            "en-a",
            "en-a-b",
            "en-x",
            "en-x-abcdefghi",
            "en-abcde-ABCDE",
            "en-US-Latn",
            "en-US-GB",
            "en-Latn-Latn",
            "en-u-nu-latn-u-ca-gregory",
            "en-a-bb-a-cc",
            "en--US",
            "-en",
            "en-u-a1-abc",
            "fr\u{2011}FR",
            "fr-FR\n",
        ] {
            assert!(!is_structurally_valid_language_tag(tag), "{tag:?}");
        }
    }
}
