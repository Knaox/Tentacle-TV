//! La TOLÉRANCE AUX FAUTES de la recherche en connexion directe (F-26) :
//! « americain » trouve « American Pie », « sherlok » trouve « Sherlock
//! Junior ». Jellyfin ne cherche qu'à la lettre (une sous-chaîne du nom) ; le
//! cœur relit donc les titres de la bibliothèque (`title_index`) avec la
//! tolérance du moteur du serveur (`apps/backend/src/services/search/
//! fuzziness.ts`) : aucune faute jusqu'à trois lettres, une de quatre à six,
//! deux au-delà — une INVERSION de deux lettres voisines compte pour une.
//! Avec un serveur Tentacle, c'est SON moteur qui tolère (relayé tel quel).
//!
//! Module pur ; sa mesure sur une grande bibliothèque : `fuzzy_tests`.

use super::text::normalize_search;

/// Combien de fautes un terme de cette longueur tolère (`fuzziness`).
pub fn fuzziness(length: usize) -> usize {
    match length {
        0..=3 => 0,
        4..=6 => 1,
        _ => 2,
    }
}

/// Les mots d'un texte, pliés (sans accent ni casse, ponctuation → espaces).
pub fn folded_words(text: &str) -> Vec<Vec<char>> {
    normalize_search(text)
        .split(' ')
        .filter(|word| !word.is_empty())
        .map(|word| word.chars().collect())
        .collect()
}

/// Un mot plié et le masque de ses lettres (a–z, 0–9, le reste sur un même bit) : une lettre du
/// terme absente du mot coûte au moins une faute — de quoi écarter presque tous les mots sans
/// mesurer leur distance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub chars: Vec<char>,
    letters: u64,
    /// Une paire soudée (« spiderman ») : elle se trouve à la lettre, jamais à une faute près.
    joined: bool,
}

impl Word {
    fn new(chars: Vec<char>, joined: bool) -> Self {
        let bit = |c: &char| match c {
            'a'..='z' => *c as u32 - 'a' as u32,
            '0'..='9' => 26 + (*c as u32 - '0' as u32),
            _ => 36,
        };
        let letters = chars.iter().fold(0_u64, |mask, c| mask | (1 << bit(c)));
        Self { chars, letters, joined }
    }
}

/// Les mots d'un NOM pour l'index : ses mots, et ses paires soudées (« spider man » se trouve
/// aussi par « spiderman »).
pub fn name_words(name: &str) -> Vec<Word> {
    let words = folded_words(name);
    let joined: Vec<Vec<char>> = words.windows(2).map(|pair| pair.concat()).collect();
    let plain = words.into_iter().map(|chars| Word::new(chars, false));
    plain
        .chain(joined.into_iter().map(|chars| Word::new(chars, true)))
        .collect()
}

/// Au-delà, un terme ne se mesure plus (il se trouve à la lettre) : les lignes tiennent sur la pile.
const MEASURED: usize = 40;

/// La distance d'édition entre deux mots — insertion, suppression, substitution, ou inversion
/// de deux lettres voisines, chacune pour une. Rend ce que `a` coûte face à `b` ENTIER, et face
/// au meilleur DÉBUT de `b` (au moins une lettre, jamais `b` entier) ; `None` au-delà de `max`.
/// Une seule passe : la dernière ligne du tableau porte la distance à chaque début de `b`.
pub fn distances(a: &[char], b: &[char], max: usize) -> (Option<usize>, Option<usize>) {
    if a.is_empty() || a.len() > MEASURED || b.len() + max < a.len() {
        return (None, None);
    }
    // Au-delà de `a.len() + max` lettres, un début de `b` est déjà trop loin.
    let width = b.len().min(a.len() + max);
    let mut rows = [[0_u8; MEASURED + 4]; 3];
    for (j, cell) in rows[1].iter_mut().enumerate().take(width + 1) {
        *cell = j as u8;
    }
    let (mut before, mut previous, mut current) = (0, 1, 2);
    for i in 1..=a.len() {
        rows[current][0] = i as u8;
        let mut least = i;
        for j in 1..=width {
            let cost = u8::from(a[i - 1] != b[j - 1]);
            let mut value = (rows[previous][j] + 1)
                .min(rows[current][j - 1] + 1)
                .min(rows[previous][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                value = value.min(rows[before][j - 2] + 1);
            }
            rows[current][j] = value;
            least = least.min(usize::from(value));
        }
        // Toute la ligne dépasse : la fin ne fera pas mieux.
        if least > max {
            return (None, None);
        }
        (before, previous, current) = (previous, current, before);
    }
    let last = &rows[previous];
    let within = |value: u8| Some(usize::from(value)).filter(|distance| *distance <= max);
    let whole = (b.len() == width).then(|| within(last[width])).flatten();
    let starts = 1..=width.min(b.len().saturating_sub(1));
    let start = starts.filter_map(|j| within(last[j])).min();
    (whole, start)
}

/// Un terme de la saisie : ses lettres, leur masque, ce qu'il tolère.
struct Term {
    chars: Vec<char>,
    letters: u64,
    max: usize,
}

/// Ce qu'un terme coûte face à un mot : 0 s'il l'égale, 1 s'il le commence (la frappe en cours
/// trouve déjà), `2 × fautes + 1` face au mot entier — et, pour le DERNIER terme,
/// `2 × fautes + 2` face au début du mot (un mot pas fini de taper, avec sa faute).
/// `None` : il ne lui répond pas.
fn term_cost(term: &Term, word: &Word, last: bool) -> Option<usize> {
    if word.chars.starts_with(&term.chars) {
        return Some(usize::from(word.chars.len() != term.chars.len()));
    }
    // Chaque lettre du terme absente du mot coûte au moins une faute ; un mot trop long ne répond
    // plus que par son début, que seul le dernier terme regarde.
    let too_long = word.chars.len() > term.chars.len() + term.max;
    if term.max == 0
        || word.joined
        || (too_long && !last)
        || (term.letters & !word.letters).count_ones() as usize > term.max
    {
        return None;
    }
    let (whole, start) = distances(&term.chars, &word.chars, term.max);
    let whole = whole.map(|typos| 2 * typos + 1);
    let start = start.filter(|_| last).map(|typos| 2 * typos + 2);
    match (whole, start) {
        (Some(whole), Some(start)) => Some(whole.min(start)),
        (whole, start) => whole.or(start),
    }
}

/// Ce qu'une saisie coûte face aux mots d'un titre : CHAQUE terme doit répondre à un mot ; la
/// somme de leurs coûts. `None` : le titre ne répond pas.
fn title_cost(terms: &[Term], words: &[Word]) -> Option<usize> {
    let mut total = 0;
    for (index, term) in terms.iter().enumerate() {
        let last = index + 1 == terms.len();
        let mut best: Option<usize> = None;
        for word in words {
            if let Some(cost) = term_cost(term, word, last) {
                best = Some(best.map_or(cost, |known| known.min(cost)));
                if cost == 0 {
                    break;
                }
            }
        }
        total += best?;
    }
    Some(total)
}

/// Un titre de l'index : son identifiant, les mots de ses noms, la longueur de son nom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexedTitle {
    pub id: String,
    pub words: Vec<Word>,
    pub length: usize,
}

impl IndexedTitle {
    /// D'après le nom du titre et son titre original (s'il diffère).
    pub fn new(id: &str, name: &str, original: Option<&str>) -> Self {
        let mut words = name_words(name);
        if let Some(original) = original.filter(|original| *original != name) {
            for word in name_words(original) {
                if !words.iter().any(|known| known.chars == word.chars) {
                    words.push(word);
                }
            }
        }
        Self {
            id: id.to_owned(),
            words,
            length: name.chars().count(),
        }
    }
}

/// Une saisie vaut-elle une relecture tolérante : au moins un terme qui tolère une faute, ou
/// plusieurs termes (Jellyfin ne les trouve que collés dans l'ordre).
pub fn worth_tolerance(query: &str) -> bool {
    let terms = folded_words(query);
    terms.len() > 1 || terms.iter().any(|term| fuzziness(term.len()) > 0)
}

/// Les titres de l'index qui répondent à la saisie À UNE FAUTE PRÈS, hors ceux déjà trouvés :
/// les moins fautifs d'abord, puis les noms les plus courts, puis l'ordre de l'index ; `max` au plus.
pub fn tolerant_ids(index: &[IndexedTitle], query: &str, found: &[&str], max: usize) -> Vec<String> {
    let terms: Vec<Term> = folded_words(query)
        .into_iter()
        .map(|chars| {
            let word = Word::new(chars, false);
            Term {
                max: fuzziness(word.chars.len()),
                letters: word.letters,
                chars: word.chars,
            }
        })
        .collect();
    if terms.is_empty() || max == 0 {
        return Vec::new();
    }
    let mut hits: Vec<(usize, usize, usize)> = index
        .iter()
        .enumerate()
        .filter_map(|(position, title)| title_cost(&terms, &title.words).map(|cost| (cost, title.length, position)))
        .filter(|(_, _, position)| !found.contains(&index[*position].id.as_str()))
        .collect();
    hits.sort_unstable();
    hits.into_iter()
        .take(max)
        .map(|(_, _, position)| index[position].id.clone())
        .collect()
}
