//! `String.prototype.localeCompare` — l'ordre de TRI des titres, à la manière
//! d'ICU (règles racine de CLDR : celles de l'anglais et du français).
//!
//! L'algorithme est celui d'Unicode (UCA), à trois forces : on compare
//! d'abord les LETTRES de bout en bout, puis les ACCENTS, puis la CASSE. Les
//! blancs et la ponctuation comptent (ils ne sont pas ignorés) et passent
//! avant les chiffres, eux-mêmes avant les lettres.
//!
//! Les poids viennent de `table.rs`, RELEVÉS sur ICU (`generate.mjs`) pour le
//! répertoire latin : ASCII, Latin-1, latin étendu A, latin étendu
//! additionnel, ponctuation générale, monnaies. Fidèle sur ce répertoire
//! (40 000 paires tirées au hasard, puis la parité ; seule exception connue :
//! « ẚ », U+1E9A) ; AU-DELÀ, une approximation assumée : symboles et
//! émojis par point de code entre la ponctuation et les chiffres, les autres
//! écritures par point de code après le latin (ICU, lui, a l'ordre propre à
//! chaque écriture). Un appareil réglé sur une langue qui retaille l'ordre
//! (suédois, espagnol traditionnel…) trierait autrement en JavaScript.

mod table;

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::OnceLock;

enum Weight {
    /// Un seul poids primaire, et son rang de casse.
    Simple {
        rank: u32,
        tertiary: u32,
    },
    /// Une lettre de base suivie d'un pseudo-accent (ø, đ, ł, les guillemets courbes).
    Variant {
        base: char,
        weight: u32,
        tertiary: u32,
    },
    /// Une ligature : ses lettres, un pseudo-accent après la première (æ, œ, ß),
    /// ou un rang de casse ajouté à chacune (« … » face à « ... »).
    Expansion {
        letters: Vec<char>,
        weight: u32,
        tertiary: u32,
    },
    Mark {
        weight: u32,
    },
    Decomposed(Vec<char>),
    Ignorable,
}

fn code_points(field: &str) -> Vec<char> {
    field
        .split('+')
        .filter_map(|hex| u32::from_str_radix(hex, 16).ok().and_then(char::from_u32))
        .collect()
}

fn number(field: Option<&&str>) -> u32 {
    field.and_then(|field| field.parse().ok()).unwrap_or(0)
}

fn weights() -> &'static HashMap<char, Weight> {
    static WEIGHTS: OnceLock<HashMap<char, Weight>> = OnceLock::new();
    WEIGHTS.get_or_init(|| {
        let mut map = HashMap::new();
        let mut load = |text: &str, build: &dyn Fn(&[&str]) -> Option<Weight>| {
            for row in text.split_whitespace() {
                let fields: Vec<&str> = row.split(':').collect();
                let point = fields.first().and_then(|field| code_points(field).first().copied());
                if let (Some(point), Some(weight)) = (point, build(&fields)) {
                    map.insert(point, weight);
                }
            }
        };
        load(table::SIMPLE, &|fields| {
            Some(Weight::Simple {
                rank: number(fields.get(1)),
                tertiary: number(fields.get(2)),
            })
        });
        load(table::VARIANTS, &|fields| {
            Some(Weight::Variant {
                base: *code_points(fields.get(1)?).first()?,
                weight: number(fields.get(2)),
                tertiary: number(fields.get(3)),
            })
        });
        load(table::EXPANSIONS, &|fields| {
            Some(Weight::Expansion {
                letters: code_points(fields.get(1)?),
                weight: number(fields.get(2)),
                tertiary: number(fields.get(3)),
            })
        });
        load(table::MARKS, &|fields| {
            Some(Weight::Mark {
                weight: number(fields.get(1)),
            })
        });
        load(table::DECOMPOSED, &|fields| {
            Some(Weight::Decomposed(code_points(fields.get(1)?)))
        });
        load(table::IGNORABLE, &|_| Some(Weight::Ignorable));
        map
    })
}

/// Les trois clés d'une chaîne : lettres, accents, casse.
#[derive(Default)]
struct Key {
    primary: Vec<u32>,
    secondary: Vec<u32>,
    tertiary: Vec<u32>,
}

/// Le poids secondaire d'une lettre sans accent : sous tous les accents.
const COMMON: u32 = 1;

impl Key {
    fn letter(&mut self, primary: u32, tertiary: u32) {
        self.primary.push(primary);
        self.secondary.push(COMMON);
        self.tertiary.push(tertiary + 1);
    }

    fn mark(&mut self, weight: u32, tertiary: u32) {
        if weight > 0 {
            self.secondary.push(weight);
            self.tertiary.push(tertiary + 1);
        }
    }

    fn push(&mut self, c: char) {
        match weights().get(&c) {
            Some(Weight::Simple { rank, tertiary }) => {
                // Deux groupes, pour loger entre eux les symboles hors répertoire.
                let group = if *rank < table::DIGIT_RANK { 0 } else { 2 << 24 };
                self.letter(group | rank, *tertiary);
            }
            Some(Weight::Variant { base, weight, tertiary }) => {
                self.push(*base);
                self.mark(*weight, *tertiary);
            }
            Some(Weight::Expansion {
                letters,
                weight,
                tertiary,
            }) => {
                for (index, letter) in letters.iter().enumerate() {
                    let from = self.tertiary.len();
                    self.push(*letter);
                    self.tertiary.iter_mut().skip(from).for_each(|rank| *rank += tertiary);
                    if index == 0 {
                        self.mark(*weight, 0);
                    }
                }
            }
            Some(Weight::Mark { weight }) => self.mark(*weight, 0),
            Some(Weight::Decomposed(parts)) => parts.iter().for_each(|part| self.push(*part)),
            Some(Weight::Ignorable) => {}
            None => self.unlisted(c),
        }
    }

    /// Hors répertoire : sans poids (commandes, caractères de mise en forme),
    /// symbole (avant les chiffres) ou lettre d'une autre écriture (après le latin).
    fn unlisted(&mut self, c: char) {
        let format =
            matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}');
        if c.is_control() || format || ('\u{0300}'..='\u{036F}').contains(&c) {
            return;
        }
        let group = if c.is_alphanumeric() { 3 << 24 } else { 1 << 24 };
        self.letter(group | u32::from(c), 0);
    }
}

fn key_of(text: &str) -> Key {
    let mut key = Key::default();
    text.chars().for_each(|c| key.push(c));
    key
}

/// `a.localeCompare(b)` : l'ordre de `a` face à `b`.
pub fn js_locale_compare(a: &str, b: &str) -> Ordering {
    let (a, b) = (key_of(a), key_of(b));
    a.primary
        .cmp(&b.primary)
        .then_with(|| a.secondary.cmp(&b.secondary))
        .then_with(|| a.tertiary.cmp(&b.tertiary))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut titles: Vec<&str>) -> Vec<&str> {
        titles.sort_by(|a, b| js_locale_compare(a, b));
        titles
    }

    #[test]
    fn letters_first_then_accents_then_case() {
        assert_eq!(
            sorted(vec!["coté", "côte", "cote", "côté"]),
            ["cote", "coté", "côte", "côté"]
        );
        assert_eq!(sorted(vec!["B", "a", "A", "b", "á"]), ["a", "A", "á", "b", "B"]);
        assert_eq!(js_locale_compare("résumé", "resume"), Ordering::Greater);
        assert_eq!(js_locale_compare("Resume", "résumé"), Ordering::Less);
        assert_eq!(js_locale_compare("a\u{0301}", "á"), Ordering::Equal);
    }

    #[test]
    fn punctuation_counts_and_comes_before_digits_and_letters() {
        let titles = vec!["ab", "a-b", "a b", "10", "2", "_a", " a", "😀", "日本", "été"];
        let expected = [" a", "_a", "😀", "10", "2", "a b", "a-b", "ab", "été", "日本"];
        assert_eq!(sorted(titles), expected);
    }

    #[test]
    fn ligatures_sort_as_their_letters() {
        assert_eq!(
            sorted(vec!["af", "æ", "ae", "ß", "st", "ss"]),
            ["ae", "æ", "af", "ss", "ß", "st"]
        );
        assert_eq!(sorted(vec!["of", "œ", "ø", "oe", "o"]), ["o", "ø", "oe", "œ", "of"]);
    }
}
