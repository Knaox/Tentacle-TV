//! `a.localeCompare(b, undefined, { numeric: true })` — l'ordre « naturel »
//! des libellés, tel que le rend l'ICU des moteurs JavaScript.
//!
//! C'est l'algorithme de collation d'Unicode, à trois niveaux : d'abord les
//! lettres et les nombres (« Version 2 » avant « Version 10 », « e » = « é »
//! = « E »), puis les accents (« e » avant « é »), puis la casse (« e » avant
//! « E »). Ponctuation et espaces COMPTENT (ils se rangent avant les
//! chiffres, eux-mêmes avant les lettres) ; une suite de chiffres vaut son
//! nombre, zéros de tête ignorés (« 02 » = « 2 »).
//!
//! Deux limites, connues et dites :
//! - le TypeScript passe `undefined` — la langue DU SYSTÈME. Le cœur n'en a
//!   pas : il rend l'ordre de la racine CLDR, celui du français et de
//!   l'anglais (un système en suédois rangerait « ä » après « z ») ;
//! - hors du répertoire de la table (latin de l'Europe de l'Ouest et du
//!   Centre, ponctuation courante), un caractère se range APRÈS tout le
//!   reste, par point de code : juste pour le grec, le cyrillique ou le
//!   chinois face au latin, approché à l'intérieur de ces écritures.

use std::cmp::Ordering;

use super::js_collate_table::{COLLATION_TABLE, DIGIT_RANK, UNKNOWN_RANK};

/// Le primaire d'un élément : son rang, puis de quoi départager deux nombres
/// (longueur, chiffres) ou deux caractères hors répertoire (point de code).
type Primary<'a> = (u32, usize, &'a [u8]);

/// Un élément de collation. `class` : la classe de combinaison canonique de
/// la marque dont il vient (0 : ce n'est pas une marque).
#[derive(Clone, Copy)]
struct Element<'a> {
    primary: Option<Primary<'a>>,
    secondary: u32,
    tertiary: u32,
    class: u32,
}

/// Ne pèse rien, mais COUPE une suite de marques (classe 0).
const IGNORED: Element<'static> = Element {
    primary: None,
    secondary: 0,
    tertiary: 0,
    class: 0,
};

/// Les poids communs : ni accent, ni majuscule.
const COMMON: u32 = 1;

/// Les caractères qu'ICU ignore à tous les niveaux (relevé sur ICU 78).
fn is_ignorable(c: char) -> bool {
    matches!(
        u32::from(c),
        0x00..=0x08 | 0x0E..=0x1F | 0x7F..=0x84 | 0x86..=0x9F | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064
            | 0x2066..=0x206F | 0xFEFF
    )
}

/// Les éléments d'un caractère du répertoire (au plus trois, 0 : aucun).
fn table_elements(c: char) -> Option<[u32; 3]> {
    let (rows, _) = COLLATION_TABLE.as_chunks::<4>();
    let row = rows.binary_search_by_key(&u32::from(c), |row| row[0]).ok()?;
    let [_, first, second, third] = rows[row];
    Some([first, second, third])
}

fn unpack<'a>(packed: u32) -> Element<'a> {
    let rank = packed >> 16;
    let no_detail: &'static [u8] = &[];
    Element {
        primary: (rank != 0).then_some((rank, 0, no_detail)),
        secondary: (packed >> 8) & 0xFF,
        tertiary: (packed >> 4) & 0xF,
        class: packed & 0xF,
    }
}

/// Une suite de chiffres ASCII vaut son NOMBRE : plus de chiffres (sans les
/// zéros de tête) l'emporte, puis les chiffres eux-mêmes.
fn number(digits: &str) -> Element<'_> {
    let trimmed = digits.trim_start_matches('0');
    let significant = if trimmed.is_empty() { "0" } else { trimmed };
    Element {
        primary: Some((DIGIT_RANK, significant.len(), significant.as_bytes())),
        secondary: COMMON,
        tertiary: COMMON,
        class: 0,
    }
}

fn elements(text: &str) -> Vec<Element<'_>> {
    let mut out: Vec<Element<'_>> = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        if c.is_ascii_digit() {
            let mut end = start + 1;
            while let Some((next, _)) = chars.next_if(|(_, digit)| digit.is_ascii_digit()) {
                end = next + 1;
            }
            out.push(number(&text[start..end]));
            continue;
        }
        if is_ignorable(c) {
            out.push(IGNORED);
            continue;
        }
        // La seule contraction du répertoire : « l· » vaut « ŀ ».
        let middle_dot = (c == 'l' || c == 'L') && chars.next_if(|(_, next)| *next == '\u{B7}').is_some();
        let looked_up = match (middle_dot, c) {
            (true, 'l') => '\u{140}',
            (true, _) => '\u{13F}',
            (false, _) => c,
        };
        match table_elements(looked_up) {
            Some([0, _, _]) => out.push(IGNORED),
            Some(packed) => out.extend(packed.into_iter().filter(|ce| *ce != 0).map(unpack)),
            None => out.push(Element {
                primary: Some((
                    UNKNOWN_RANK,
                    usize::try_from(u32::from(c)).unwrap_or(usize::MAX),
                    &[][..],
                )),
                secondary: COMMON,
                tertiary: COMMON,
                class: 0,
            }),
        }
    }
    reorder_marks(&mut out);
    out
}

/// L'ordre canonique d'Unicode : dans une suite de marques, tri STABLE par
/// classe de combinaison (« é » + cédille = « e » + cédille + aigu).
fn reorder_marks(elements: &mut [Element<'_>]) {
    let mut start = 0;
    while start < elements.len() {
        if elements[start].class == 0 {
            start += 1;
            continue;
        }
        let length = elements[start..]
            .iter()
            .take_while(|element| element.class != 0)
            .count();
        elements[start..start + length].sort_by_key(|element| element.class);
        start += length;
    }
}

/// Les primaires d'une chaîne, dans l'ordre : le premier niveau.
fn primaries<'a>(side: &[Element<'a>]) -> Vec<Primary<'a>> {
    side.iter().filter_map(|element| element.primary).collect()
}

/// Les poids non nuls d'un niveau (accents, puis casse).
fn weights(side: &[Element<'_>], pick: impl Fn(&Element<'_>) -> u32) -> Vec<u32> {
    side.iter().map(pick).filter(|weight| *weight != 0).collect()
}

/// `a.localeCompare(b, undefined, { numeric: true })`, dans l'ordre de la racine CLDR.
pub fn js_locale_compare_numeric(a: &str, b: &str) -> Ordering {
    let (left, right) = (elements(a), elements(b));
    primaries(&left)
        .cmp(&primaries(&right))
        .then_with(|| weights(&left, |element| element.secondary).cmp(&weights(&right, |element| element.secondary)))
        .then_with(|| weights(&left, |element| element.tertiary).cmp(&weights(&right, |element| element.tertiary)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut labels: Vec<&str>) -> Vec<&str> {
        labels.sort_by(|a, b| js_locale_compare_numeric(a, b));
        labels
    }

    #[test]
    fn numbers_sort_by_value_and_leading_zeros_do_not_count() {
        assert_eq!(
            sorted(vec!["Version 10", "Version 2", "Version 1"]),
            ["Version 1", "Version 2", "Version 10"]
        );
        assert_eq!(js_locale_compare_numeric("02", "2"), Ordering::Equal);
        assert_eq!(js_locale_compare_numeric("007", "7a"), Ordering::Less);
        assert_eq!(js_locale_compare_numeric("1.5", "1.10"), Ordering::Less);
        assert_eq!(js_locale_compare_numeric("720p", "1080p"), Ordering::Less);
    }

    #[test]
    fn letters_first_then_accents_then_case() {
        assert_eq!(
            sorted(vec!["côté", "coté", "côte", "cote"]),
            ["cote", "coté", "côte", "côté"]
        );
        assert_eq!(js_locale_compare_numeric("a", "B"), Ordering::Less);
        assert_eq!(js_locale_compare_numeric("a", "A"), Ordering::Less);
        assert_eq!(js_locale_compare_numeric("résumé", "resume"), Ordering::Greater);
        assert_eq!(js_locale_compare_numeric("Director's Cut", "Théâtrale"), Ordering::Less);
        // Décomposé ou précomposé, c'est le même texte.
        assert_eq!(
            js_locale_compare_numeric("The\u{301}a\u{302}trale", "Théâtrale"),
            Ordering::Equal
        );
    }

    #[test]
    fn punctuation_counts_and_sorts_before_digits_and_letters() {
        assert_eq!(
            sorted(vec!["a", "1", "$", "-", " ", "_"]),
            [" ", "_", "-", "$", "1", "a"]
        );
        assert_eq!(js_locale_compare_numeric("a b", "ab"), Ordering::Less);
        // Les guillemets typographiques valent l'apostrophe, à l'accent près.
        assert_eq!(js_locale_compare_numeric("'b", "\u{2019}a"), Ordering::Greater);
        assert_eq!(js_locale_compare_numeric("'", "\u{2019}"), Ordering::Less);
    }

    #[test]
    fn ligatures_expand_and_out_of_table_scripts_come_last() {
        assert_eq!(js_locale_compare_numeric("ae", "æ"), Ordering::Less);
        assert_eq!(js_locale_compare_numeric("æ", "af"), Ordering::Less);
        assert_eq!(js_locale_compare_numeric("l\u{B7}", "\u{140}"), Ordering::Equal);
        assert_eq!(js_locale_compare_numeric("z", "я"), Ordering::Less);
        assert_eq!(js_locale_compare_numeric("α", "я"), Ordering::Less);
        assert_eq!(js_locale_compare_numeric("a\u{1}b", "ab"), Ordering::Equal);
        assert_eq!(js_locale_compare_numeric("", ""), Ordering::Equal);
        assert_eq!(js_locale_compare_numeric("", "a"), Ordering::Less);
    }

    #[test]
    fn marks_are_put_in_canonical_order_and_an_ignorable_cuts_their_run() {
        // « é » + cédille = « e » + cédille + aigu.
        assert_eq!(
            js_locale_compare_numeric("é\u{327}", "e\u{327}\u{301}"),
            Ordering::Equal
        );
        assert_ne!(
            js_locale_compare_numeric("e\u{301}\u{FEFF}\u{327}", "e\u{327}\u{FEFF}\u{301}"),
            Ordering::Equal
        );
    }
}
