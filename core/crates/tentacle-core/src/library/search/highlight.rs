//! Le SURLIGNAGE d'un résultat — portage de `searchHighlight.ts` (shared) : quelles plages du texte
//! ORIGINAL répondent aux termes tapés. Le moteur compare des formes PLIÉES (« Pokémon » y est
//! « pokemon ») : on plie lettre à lettre en notant d'où vient chaque caractère plié. Seuls les DÉBUTS
//! de mot comptent (préfixes) : « man » surligne « Man » dans « Spider-Man », pas la fin de
//! « Batman » ; une correspondance approchée ne surligne rien.
//!
//! Les plages sont en OCTETS du texte Rust (là où le TypeScript compte des unités UTF-16).

use crate::extensions::search_read::fold_for_search;

/// Un caractère qui sépare les mots une fois plié (`SEPARATOR`).
fn separates(c: char) -> bool {
    c.is_whitespace()
        || "-_.,;:!?'\"`´’‘“”«»()[]{}<>/\\|@#$%^&*+=~·–—。、・「」『』（）【】！？：；…¡¿®™©°•†‡§¶".contains(c)
}

/// Les termes d'une saisie, pliés (les mots de `foldForSearch`).
pub fn query_terms(query: &str) -> Vec<String> {
    fold_for_search(query)
        .split(' ')
        .filter(|term| !term.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Plages `[début, fin)` (octets) de `text` à surligner pour ces termes pliés, fusionnées et triées.
pub fn highlight_ranges(text: &str, terms: &[String]) -> Vec<(usize, usize)> {
    let mut wanted: Vec<&str> = terms.iter().map(String::as_str).filter(|t| !t.is_empty()).collect();
    wanted.sort_unstable();
    wanted.dedup();
    wanted.sort_by_key(|term| std::cmp::Reverse(term.chars().count()));
    if wanted.is_empty() || text.is_empty() {
        return Vec::new();
    }
    // Le texte plié, caractère par caractère, et pour chacun l'octet (début, fin) d'où il vient.
    let mut folded: Vec<char> = Vec::new();
    let mut origin: Vec<(usize, usize)> = Vec::new();
    for (at, c) in text.char_indices() {
        let span = (at, at + c.len_utf8());
        let piece = if separates(c) {
            " ".to_owned()
        } else {
            fold_for_search(&c.to_string())
        };
        for f in piece.chars() {
            folded.push(f);
            origin.push(span);
        }
    }
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for i in 0..folded.len() {
        let starts_word = folded[i] != ' ' && (i == 0 || folded[i - 1] == ' ');
        if !starts_word {
            continue;
        }
        let found = wanted.iter().find(|term| {
            let term: Vec<char> = term.chars().collect();
            folded.get(i..i + term.len()) == Some(&term[..])
        });
        let Some(term) = found else { continue };
        let last = i + term.chars().count() - 1;
        ranges.push((origin[i].0, origin[last].1));
    }
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (start, end) in ranges {
        match merged.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    merged
}

/// Les mêmes plages en unités UTF-16 — les index d'une chaîne JavaScript (`slice`), pour la porte.
pub fn highlight_ranges_utf16(text: &str, terms: &[String]) -> Vec<(usize, usize)> {
    let units = |bytes: usize| text[..bytes].encode_utf16().count();
    highlight_ranges(text, terms)
        .into_iter()
        .map(|(start, end)| (units(start), units(end)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(text: &str, query: &str) -> Vec<String> {
        highlight_ranges(text, &query_terms(query))
            .into_iter()
            .map(|(a, b)| text[a..b].to_owned())
            .collect()
    }

    #[test]
    fn only_word_starts_light_up_and_folding_maps_back_to_the_original() {
        assert_eq!(marked("Spider-Man", "man"), ["Man"]);
        assert!(marked("Batman", "man").is_empty(), "pas une fin de mot");
        assert_eq!(marked("Pokémon : le film", "poke"), ["Poké"]);
        assert_eq!(marked("L'Œil du loup", "oeil"), ["Œil"]);
        assert_eq!(
            marked("Harry Potter", "hary"),
            Vec::<String>::new(),
            "une approchée ne surligne rien"
        );
        assert_eq!(marked("La Nuit des morts-vivants", "nuit morts"), ["Nuit", "morts"]);
        assert!(marked("", "a").is_empty());
        assert!(marked("Matrix", "  ").is_empty());
    }
}
