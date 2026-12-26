//! LES REQUÊTES QU'ON PROPOSE pendant la frappe, d'une pression : la suite du meilleur résultat, une franchise commune,
//! une collection, une personne. PUR. La règle est celle des autres apps (`searchSuggestions.ts` de shared).
use super::text::normalize_search;

const MOST: usize = 4;
/// Assez de titres pour voir une franchise, pas au point d'en noyer une.
const FRANCHISE_POOL: usize = 12;
/// Ce qu'une franchise ne garde pas en bout : « Harry Potter et » → « Harry Potter ».
const LINK_WORDS: [&str; 16] = [
    "et", "la", "le", "les", "l", "de", "du", "des", "d", "un", "une", "the", "and", "of", "a", "an",
];

/// La franchise commune aux titres qui commencent par la saisie : « harr » → « Harry Potter ». Mot à mot, dans la casse
/// du premier titre ; rien à moins de deux titres, ou si elle n'ajoute rien.
pub fn franchise(names: &[&str], typed: &str) -> Option<String> {
    let folded = normalize_search(typed.trim());
    if folded.is_empty() {
        return None;
    }
    let words: Vec<Vec<&str>> = (names.iter())
        .filter(|name| normalize_search(name).starts_with(&folded))
        .map(|name| name.split_whitespace().collect())
        .collect();
    let [first, rest @ ..] = words.as_slice() else {
        return None;
    };
    if rest.is_empty() {
        return None;
    }
    let same = |at: usize| {
        let word = normalize_search(first[at]);
        rest.iter()
            .all(|other| other.get(at).is_some_and(|other| normalize_search(other) == word))
    };
    let mut kept = (0..first.len()).take_while(|at| same(*at)).count();
    // « : » se plie en rien, « et » est un mot de liaison : aucun ne finit une franchise.
    while kept > 0 {
        let last = normalize_search(first[kept - 1]);
        if !last.is_empty() && !LINK_WORDS.contains(&last.as_str()) {
            break;
        }
        kept -= 1;
    }
    let prefix = first[..kept].join(" ");
    let prefix = prefix
        .trim_end_matches([' ', ':', ',', '.', ';', '–', '—', '-'])
        .to_owned();
    (normalize_search(&prefix).chars().count() > folded.chars().count()).then_some(prefix)
}

/// `lead` : le meilleur résultat ; `titles`, `collections`, `people` : ce que la réponse a trouvé, dans son ordre.
pub fn queries(typed: &str, lead: Option<&str>, titles: &[&str], collections: &[&str], people: &[&str]) -> Vec<String> {
    let folded = normalize_search(typed.trim());
    if folded.is_empty() {
        return Vec::new();
    }
    let begins = |name: &&&str| normalize_search(name).starts_with(&folded);
    let pool = &titles[..titles.len().min(FRANCHISE_POOL)];
    let offered = (franchise(pool, typed).into_iter())
        .chain(lead.iter().filter(begins).map(|name| (*name).to_owned()))
        .chain(
            collections
                .iter()
                .chain(people)
                .filter(begins)
                .map(|name| (*name).to_owned()),
        );
    let mut taken = vec![folded.clone()];
    let mut out = Vec::new();
    for query in offered {
        let key = normalize_search(&query);
        if !key.is_empty() && !taken.contains(&key) {
            taken.push(key);
            out.push(query);
        }
    }
    out.truncate(MOST);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const POTTER: [&str; 4] = [
        "Harry Potter et la Chambre des secrets",
        "Harry Potter et la Coupe de feu",
        "Harry Potter et l'Ordre du Phénix",
        "Harry Potter et les Reliques de la Mort : 1re partie",
    ];

    #[test]
    fn a_franchise_is_what_the_titles_share_without_a_link_word_at_the_end() {
        assert_eq!(franchise(&POTTER, "harr").as_deref(), Some("Harry Potter"));
        let star = ["Star Wars : Épisode I", "Star Wars : L'Empire contre-attaque"];
        assert_eq!(franchise(&star, "star").as_deref(), Some("Star Wars"));
        assert_eq!(franchise(&["Dune"], "du"), None, "un seul titre");
        assert_eq!(franchise(&POTTER, "harry potter et la c"), None, "elle n'ajoute rien");
        assert_eq!(franchise(&["The Batman", "The Boys"], "th"), None);
        let harry = ["Harry Potter et la Coupe de feu", "Quand Harry rencontre Sally"];
        assert_eq!(franchise(&harry, "harr"), None);
    }

    #[test]
    fn what_is_offered_begins_like_the_words_typed_once_each() {
        let found = queries(
            "harr",
            Some(POTTER[0]),
            &POTTER,
            &["Harry Potter - Saga"],
            &["Harrison Ford", "Tom Harris"],
        );
        assert_eq!(
            found,
            ["Harry Potter", POTTER[0], "Harry Potter - Saga", "Harrison Ford"]
        );
        assert!(
            queries("dune", Some("Dune"), &["Dune"], &[], &[]).is_empty(),
            "déjà tapé"
        );
        assert!(queries("  ", None, &POTTER, &[], &[]).is_empty());
    }
}
