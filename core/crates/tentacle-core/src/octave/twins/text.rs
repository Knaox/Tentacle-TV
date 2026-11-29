//! Les TEXTES de la règle « même morceau » — `music/musicLibraryMatch.ts` : `matchText`, `stripTitleNoise` /
//! `baseTitle` (un invité, l'œuvre d'où il vient, une remasterisation ne changent pas l'enregistrement ; une version,
//! si). Les expressions de JavaScript y sont recopiées motif pour motif (`pattern.rs`) ; les mots d'un crédit et
//! d'une édition d'album : `words.rs`.

use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;

use super::pattern::{
    P, is_letter, js_space, leftmost_start, letter_or_digit, matches_at, not_line_end, opt, plus, seq_of, star_of,
    test, text,
};

/// Casse, accents, ponctuation et espaces mis de côté (« Feel Good Inc. » = « feel good inc »).
pub fn match_text(input: &str) -> String {
    let lowered = input
        .nfkd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect::<String>()
        .to_lowercase();
    let mut out = String::with_capacity(lowered.len());
    let mut gap = false;
    let mut push = |c: char, out: &mut String| {
        if letter_or_digit(c) {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    };
    for c in lowered.chars() {
        match c {
            '\'' | '\u{2019}' | '`' => {}
            '&' => {
                for part in [' ', 'a', 'n', 'd', ' '] {
                    push(part, &mut out);
                }
            }
            _ => push(c, &mut out),
        }
    }
    out
}

fn not_closer(c: char) -> bool {
    c != ')' && c != ']'
}

fn spaces() -> P {
    plus(P::Class(js_space))
}

fn four_digits() -> P {
    seq_of((0..4).map(|_| P::Class(|c| c.is_ascii_digit())).collect())
}

/// `NOISE_WORDS` : ce qui ne change pas l'enregistrement, aussi dans les mots d'une boutique traduite.
fn noise_words() -> P {
    P::Alt(vec![
        text("feat"),
        text("ft"),
        text("featuring"),
        text("with"),
        text("avec"),
        text("con"),
        text("mit"),
        text("from"),
        text("extrait"),
        seq_of(vec![text("tir"), P::OneOf("ée"), opt(text("e")), opt(text("s"))]),
        seq_of(vec![text("issu"), opt(text("e")), opt(text("s"))]),
        text("bande originale"),
        seq_of(vec![text("de la s"), P::OneOf("ée"), text("rie")]),
        text("du film"),
        seq_of(vec![text("de la pel"), P::OneOf("íi"), text("cula")]),
        seq_of(vec![text("aus de"), P::OneOf("rm")]),
        text("dalla serie"),
        text("dal film"),
        seq_of(vec![text("da s"), P::OneOf("ée"), text("rie")]),
        text("do filme"),
        seq_of(vec![text("remaster"), star_of(P::Class(is_letter))]),
        text("prod"),
    ])
}

/// Un mot de bruit en `i`, que ne suit ni lettre ni chiffre (`(?:NOISE_WORDS)(?![\p{L}\p{N}])`).
static NOISE_AT: LazyLock<P> = LazyLock::new(|| seq_of(vec![noise_words(), P::NotAhead(letter_or_digit)]));

/// Où `NOISE_GROUP` (`\s*[([](?:[^)\]]*[^\p{L}\p{N})\]])?(?:NOISE_WORDS)(?![\p{L}\p{N}])[^)\]]*[)\]]`) trouve
/// ses groupes, en un parcours LINÉAIRE — rendu au moteur de motifs, un titre fait de « ((((… » coûtait O(n³). Le
/// contenu d'un groupe va de l'ouverture à la PREMIÈRE fermeture (aucune part du motif n'en franchit une) ; il porte
/// un bruit si un mot de bruit y commence au début ou juste après un caractère qui n'est ni lettre ni chiffre.
fn noise_groups(s: &[char]) -> Vec<(usize, usize)> {
    let n = s.len();
    // `good[i]` : un mot de bruit commence en `i`, à une borne gauche ; `before[i]` : combien avant `i`.
    let mut before = vec![0usize; n + 1];
    for i in 0..n {
        let bounded = i == 0 || !letter_or_digit(s[i - 1]);
        let good = bounded && not_closer(s[i]) && matches_at(&NOISE_AT, s, i);
        before[i + 1] = before[i] + usize::from(good);
    }
    // La première fermeture à partir de `i`.
    let mut closer = vec![None; n + 1];
    for i in (0..n).rev() {
        closer[i] = if not_closer(s[i]) { closer[i + 1] } else { Some(i) };
    }
    let (mut out, mut i) = (Vec::new(), 0);
    while i < n {
        let mut open = i;
        while open < n && js_space(s[open]) {
            open += 1;
        }
        let found = (open < n && matches!(s[open], '(' | '['))
            .then(|| closer[open + 1])
            .flatten()
            .filter(|&close| before[close] > before[open + 1]);
        match found {
            Some(close) => {
                out.push((i, close + 1));
                i = close + 1;
            }
            // Ni ce blanc, ni ceux qui suivent, ni ce caractère ne commencent un groupe.
            None => i = open + 1,
        }
    }
    out
}

/// `VERSION_WORDS` : une version n'est jamais un bruit, même « (Live from Wembley) ».
static VERSION_WORDS: LazyLock<P> = LazyLock::new(|| {
    seq_of(vec![
        P::Alt(vec![P::Start, P::Class(|c| !letter_or_digit(c))]),
        P::Alt(vec![
            text("live"),
            text("remix"),
            text("mix"),
            text("acoustic"),
            text("acoustique"),
            seq_of(vec![text("ac"), P::OneOf("uú"), text("stico")]),
            text("unplugged"),
            text("instrumental"),
            text("demo"),
            text("edit"),
            seq_of(vec![text("karaok"), P::OneOf("eé")]),
            text("en vivo"),
            text("en direct"),
            text("dal vivo"),
        ]),
        P::NotAhead(letter_or_digit),
    ])
});

/// `NOISE_TAIL` : « feat. … », « - Remastered 2011 », « - from … » en fin de titre.
static NOISE_TAIL: LazyLock<P> = LazyLock::new(|| {
    let rest = || star_of(P::Class(not_line_end));
    seq_of(vec![
        spaces(),
        opt(seq_of(vec![text("-"), spaces()])),
        P::Alt(vec![
            seq_of(vec![
                opt(text("(")),
                star_of(P::Class(js_space)),
                P::Alt(vec![text("feat"), text("ft"), text("featuring")]),
                opt(text(".")),
                P::Class(js_space),
                rest(),
            ]),
            seq_of(vec![
                text("-"),
                spaces(),
                opt(seq_of(vec![four_digits(), spaces()])),
                text("remaster"),
                star_of(P::Class(is_letter)),
                opt(seq_of(vec![spaces(), four_digits()])),
                opt(seq_of(vec![spaces(), text("version")])),
            ]),
            seq_of(vec![
                text("-"),
                spaces(),
                P::Alt(vec![
                    text("from"),
                    text("extrait"),
                    seq_of(vec![text("tir"), P::OneOf("ée"), opt(text("e"))]),
                    seq_of(vec![text("issu"), opt(text("e"))]),
                ]),
                P::Class(js_space),
                rest(),
            ]),
        ]),
        P::End,
    ])
});

fn js_trim(chars: &[char]) -> String {
    let start = chars.iter().position(|&c| !js_space(c)).unwrap_or(chars.len());
    let end = chars.iter().rposition(|&c| !js_space(c)).map_or(start, |i| i + 1);
    chars[start..end].iter().collect()
}

/// Le titre sans ce qui ne change pas l'enregistrement, tel quel (casse et accents gardés).
pub fn strip_title_noise(title: &str) -> String {
    let chars: Vec<char> = title.chars().collect();
    let mut kept: Vec<char> = Vec::with_capacity(chars.len());
    let mut from = 0;
    for (start, end) in noise_groups(&chars) {
        kept.extend_from_slice(&chars[from..start]);
        let group = &chars[start..end];
        if test(&VERSION_WORDS, group) {
            kept.extend_from_slice(group);
        } else {
            kept.push(' ');
        }
        from = end;
    }
    kept.extend_from_slice(&chars[from..]);
    if let Some(start) = leftmost_start(&NOISE_TAIL, &kept) {
        kept.truncate(start);
    }
    let stripped = js_trim(&kept);
    if match_text(&stripped).is_empty() {
        title.to_owned()
    } else {
        stripped
    }
}

/// Le titre de BASE : sans invité, sans « (from … ) », sans « - Remastered 2011 » — une version (live, remix) reste.
pub fn base_title(title: &str) -> String {
    match_text(&strip_title_noise(title))
}
