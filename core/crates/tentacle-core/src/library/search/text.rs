//! La RECHERCHE par le texte : comparer une saisie à un titre sans égard aux
//! accents, à la casse ni à la ponctuation. Portage à l'identique de
//! `packages/shared/src/utils/textSearch.ts` et de `rankResults`
//! (`packages/api-client/src/hooks/useSearchItems.ts`).
//!
//! C'est la recherche du mode DIRECT : Jellyfin cherche (`searchTerm`), et si
//! la saisie entière ne rend rien, on relance sur son mot le plus long puis on
//! reclasse sur la saisie complète.

use super::nfd::nfd;
use crate::jellyfin::models::MediaItem;
use crate::text::{is_js_whitespace, js_trim};

/// La ponctuation qui sépare des mots (celle de `SEPARATORS`).
const SEPARATORS: &str = "-_.,;:!?'\"`´’‘“”«»()[]{}<>/\\|@#$%^&*+=~·–—。、・「」『』（）【】！？：；";

/// Une saisie ou un titre, prêt à être comparé : sans diacritique, en
/// minuscules, la ponctuation et les blancs réduits à UN espace, sans bords.
pub fn normalize_search(value: &str) -> String {
    let bare: String = nfd(value)
        .chars()
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .collect();
    let mut out = String::with_capacity(bare.len());
    for c in bare.to_lowercase().chars() {
        if SEPARATORS.contains(c) || is_js_whitespace(c) {
            if !out.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
    }
    js_trim(&out).to_owned()
}

/// La longueur d'un texte comme JavaScript la compte (unités UTF-16).
fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

const MIN_WORD_LENGTH: usize = 3;

/// Le terme de repli d'une saisie de plusieurs mots : son mot le plus long
/// (le premier, à égalité), s'il a au moins trois caractères.
pub fn fallback_term(query: &str) -> Option<String> {
    let normalized = normalize_search(query);
    let words: Vec<&str> = normalized.split(' ').filter(|word| !word.is_empty()).collect();
    if words.len() < 2 {
        return None;
    }
    let mut best = "";
    for word in words {
        if js_len(word) > js_len(best) {
            best = word;
        }
    }
    (js_len(best) >= MIN_WORD_LENGTH).then(|| best.to_owned())
}

const EXACT: i64 = 1000;
const PREFIX: i64 = 800;
const SUBSTRING: i64 = 600;
const JOINED_SUBSTRING: i64 = 500;
const SCATTERED_WORDS: i64 = 400;

/// `candidate.indexOf(query)`, en unités UTF-16.
fn js_index_of(candidate: &str, query: &str) -> Option<usize> {
    candidate.find(query).map(|at| js_len(&candidate[..at]))
}

fn penalty(candidate: &str, query: &str) -> i64 {
    (js_len(candidate) as i64 - js_len(query) as i64).clamp(0, 100)
}

/// À quel point un titre répond à une saisie : 1000 l'égalité, puis le
/// préfixe, la sous-chaîne, la sous-chaîne sans espaces, tous les mots en
/// début de mots ; 0 : il ne répond pas. Un titre plus long perd des points.
pub fn search_score(candidate: &str, query: &str) -> i64 {
    let c = normalize_search(candidate);
    let q = normalize_search(query);
    if c.is_empty() || q.is_empty() {
        return 0;
    }
    if c == q {
        return EXACT;
    }
    let penalty = penalty(&c, &q);
    if c.starts_with(&q) {
        return PREFIX - penalty;
    }
    if let Some(at) = js_index_of(&c, &q) {
        return SUBSTRING - at.min(60) as i64 - penalty;
    }
    if let Some(at) = js_index_of(&c.replace(' ', ""), &q.replace(' ', "")) {
        return JOINED_SUBSTRING - at.min(60) as i64 - penalty;
    }
    let all_present = q
        .split(' ')
        .all(|word| c.split(' ').any(|candidate_word| candidate_word.starts_with(word)));
    if all_present { SCATTERED_WORDS - penalty } else { 0 }
}

/// Un titre répond-il à la saisie ? Une saisie vide laisse tout passer.
pub fn matches_search(candidate: &str, query: &str) -> bool {
    js_trim(query).is_empty() || search_score(candidate, query) > 0
}

/// Reclasse une réponse ÉLARGIE sur la saisie complète : ce qui n'y répond
/// pas est écarté — sauf si rien n'y répond ; à score égal, l'ordre reçu.
pub fn rank_results(items: &[MediaItem], query: &str) -> Vec<MediaItem> {
    let scored: Vec<(i64, &MediaItem)> = items
        .iter()
        .map(|item| (search_score(&item.name, query), item))
        .collect();
    let mut kept: Vec<(i64, &MediaItem)> = scored.iter().copied().filter(|(score, _)| *score > 0).collect();
    if kept.is_empty() {
        kept = scored;
    }
    kept.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    kept.into_iter().map(|(_, item)| item.clone()).collect()
}
