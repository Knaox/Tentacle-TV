//! Les MOTS d'un crédit et d'un titre d'album — `music/musicLibraryMatch.ts` : `withoutEditionGroups` (l'édition
//! d'un album : « Deluxe », « 2016 Remaster »…) et `creditNames` (« A feat. B & C » → a, b, c). Leurs expressions
//! n'ont pas le drapeau `u` : bornes de mot et casse y sont ASCII.

use std::collections::HashSet;

use super::text::match_text;

/// `\w` de JavaScript sans le drapeau `u`.
fn ascii_word(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
}

/// `\b` en `i`.
fn boundary(s: &[char], i: usize) -> bool {
    ascii_word(i.checked_sub(1).and_then(|j| s.get(j))) != ascii_word(s.get(i))
}

/// Le texte `word` en `i`, casse ASCII mise de côté (une expression sans `u`).
fn ascii_at(s: &[char], i: usize, word: &str) -> Option<usize> {
    let mut j = i;
    for want in word.chars() {
        match s.get(j) {
            Some(c) if c.eq_ignore_ascii_case(&want) => j += 1,
            _ => return None,
        }
    }
    Some(j)
}

/// `EDITION_WORD` : `\b(?:deluxe|…|collectors?|remaster(?:ed)?)\b`, sans casse.
fn has_edition_word(s: &[char]) -> bool {
    const WORDS: [&str; 12] = [
        "deluxe",
        "edition",
        "expanded",
        "explicit",
        "clean",
        "bonus",
        "anniversary",
        "special",
        "collectors",
        "collector",
        "remastered",
        "remaster",
    ];
    (0..s.len()).any(|i| {
        boundary(s, i)
            && WORDS
                .iter()
                .any(|word| ascii_at(s, i, word).is_some_and(|end| boundary(s, end)))
    })
}

/// Le titre sans ses groupes d'édition : chaque « (…) » ou « […] » (fermé par le premier « ) » ou « ] ») qui dit une
/// édition — parcours linéaire, comme le TypeScript.
pub fn without_edition_groups(title: &str) -> String {
    let chars: Vec<char> = title.chars().collect();
    let (mut out, mut from, mut open) = (String::new(), 0, 0);
    while open < chars.len() {
        if chars[open] != '(' && chars[open] != '[' {
            open += 1;
            continue;
        }
        let mut close = open + 1;
        while close < chars.len() && chars[close] != ')' && chars[close] != ']' {
            close += 1;
        }
        if close >= chars.len() {
            break;
        }
        if has_edition_word(&chars[open + 1..close]) {
            out.extend(&chars[from..open]);
            out.push(' ');
            from = close + 1;
        }
        open = close + 1;
    }
    out.extend(&chars[from..]);
    out
}

/// `CREDIT_SPLIT` en `i` : la longueur du séparateur, la première alternative qui aboutit.
fn credit_split_at(s: &[char], i: usize) -> Option<usize> {
    if matches!(s[i], ',' | ';' | '/' | '&' | '+') {
        return Some(1);
    }
    if !boundary(s, i) {
        return None;
    }
    let dot = |end: usize| if s.get(end) == Some(&'.') { end + 1 } else { end };
    let whole = |word: &str| ascii_at(s, i, word).filter(|&end| boundary(s, end));
    whole("and")
        .or_else(|| ascii_at(s, i, "feat").map(dot))
        .or_else(|| ascii_at(s, i, "ft").map(dot))
        .or_else(|| whole("featuring"))
        .or_else(|| whole("with"))
        .or_else(|| whole("x"))
        .or_else(|| ascii_at(s, i, "vs").map(dot))
        .map(|end| end - i)
}

/// `name.split(CREDIT_SPLIT)`.
fn credit_parts(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let (mut parts, mut from, mut i) = (Vec::new(), 0, 0);
    while i < chars.len() {
        match credit_split_at(&chars, i) {
            Some(len) => {
                parts.push(chars[from..i].iter().collect());
                i += len;
                from = i;
            }
            None => i += 1,
        }
    }
    parts.push(chars[from..].iter().collect());
    parts
}

/// Les noms d'un crédit : chaque nom entier, et chacun des artistes qu'il réunit (« A feat. B & C » → a, b, c).
pub fn credit_names<'a>(names: impl IntoIterator<Item = &'a str>) -> HashSet<String> {
    let mut out = HashSet::new();
    for name in names {
        let whole = match_text(name);
        if !whole.is_empty() {
            out.insert(whole);
        }
        for part in credit_parts(name) {
            let part = match_text(&part);
            if !part.is_empty() {
                out.insert(part);
            }
        }
    }
    out
}
