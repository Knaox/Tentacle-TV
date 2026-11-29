//! Un petit moteur de MOTIFS, fidèle aux expressions de JavaScript qu'il remplace (drapeaux `iu`) : le moteur n'a pas
//! de moteur d'expressions régulières, et celles du contrat (`musicLibraryMatch.ts`) ont des lookahead.
//!
//! La règle ne demande jamais QUELLE fin le retour arrière de JavaScript aurait choisie — seulement s'il existe une
//! correspondance, et où commence la plus à gauche (un motif ancré en fin, `$`, finit toujours au bout). Le motif
//! s'évalue donc par ENSEMBLES de positions atteintes, chacune avec le plus petit départ qui y mène : mêmes réponses,
//! en un temps linéaire par motif là où le retour arrière devenait cubique (`\s+ … \s*` sur une longue suite de
//! blancs — la même faiblesse que le TypeScript, que le cœur n'a pas à recopier).

use super::chars::fold;
pub(super) use super::chars::{is_letter, js_space, letter_or_digit, not_line_end};

/// Un motif. Les textes s'écrivent en minuscules ; ils se comparent sans casse.
pub(super) enum P {
    /// Un texte, sans casse.
    Text(&'static str),
    /// Un caractère parmi ceux-là (`[ée]`), sans casse.
    OneOf(&'static str),
    /// Un caractère d'une classe (`\s`, `\d`, `\p{L}`, `[^)\]]`…).
    Class(fn(char) -> bool),
    Seq(Vec<P>),
    Alt(Vec<P>),
    /// `?`, gourmand.
    Opt(Box<P>),
    /// `*`, gourmand.
    Star(Box<P>),
    /// `+`, gourmand.
    Plus(Box<P>),
    /// `(?![…])` : le caractère suivant n'est pas de la classe (ou il n'y en a plus).
    NotAhead(fn(char) -> bool),
    /// `^`.
    Start,
    /// `$` (sans le drapeau `m`).
    End,
}

/// Les positions atteintes, triées, chacune avec le plus petit départ qui y mène.
type Reach = Vec<(usize, usize)>;

/// L'union de deux ensembles (le plus petit départ gagne).
fn merge(a: Reach, b: Reach) -> Reach {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut a, mut b) = (a.into_iter().peekable(), b.into_iter().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (Some((p, x)), Some((q, y))) => {
                if p <= q {
                    a.next();
                }
                if q <= p {
                    b.next();
                }
                out.push(if p == q {
                    (p, x.min(y))
                } else if p < q {
                    (p, x)
                } else {
                    (q, y)
                });
            }
            (Some(_), None) => {
                out.extend(a);
                break;
            }
            (None, Some(_)) => {
                out.extend(b);
                break;
            }
            (None, None) => break,
        }
    }
    out
}

fn text_end(text: &str, s: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    for want in text.chars() {
        match s.get(j) {
            Some(&c) if fold(c) == want => j += 1,
            _ => return None,
        }
    }
    Some(j)
}

fn step(from: Reach, s: &[char], class: impl Fn(char) -> bool) -> Reach {
    from.into_iter()
        .filter(|&(i, _)| s.get(i).is_some_and(|&c| class(c)))
        .map(|(i, start)| (i + 1, start))
        .collect()
}

/// Une classe répétée (`\s*`, `\p{L}*`, `.*`) : un seul passage de gauche à droite.
fn sweep(class: fn(char) -> bool, s: &[char], from: Reach) -> Reach {
    let mut out = Vec::new();
    let mut inputs = from.into_iter().peekable();
    let Some(&(mut i, _)) = inputs.peek() else {
        return out;
    };
    let mut carry: Option<usize> = None;
    loop {
        let mut here = carry;
        if let Some(&(p, start)) = inputs.peek()
            && p == i
        {
            here = Some(here.map_or(start, |carried| carried.min(start)));
            inputs.next();
        }
        if let Some(start) = here {
            out.push((i, start));
        }
        carry = here.filter(|_| s.get(i).is_some_and(|&c| class(c)));
        if carry.is_some() {
            i += 1;
        } else if let Some(&(p, _)) = inputs.peek() {
            i = p;
        } else {
            break;
        }
    }
    out
}

fn star(inner: &P, s: &[char], from: Reach) -> Reach {
    if let P::Class(class) = inner {
        return sweep(*class, s, from);
    }
    // Le cas général : jusqu'à ce que plus rien de neuf (ou de plus à gauche) ne s'atteigne.
    let (mut all, mut frontier) = (from.clone(), from);
    while !frontier.is_empty() {
        let fresh: Reach = eval(inner, s, frontier)
            .into_iter()
            .filter(|&(i, start)| match all.binary_search_by_key(&i, |&(p, _)| p) {
                Ok(k) => start < all[k].1,
                Err(_) => true,
            })
            .collect();
        all = merge(all, fresh.clone());
        frontier = fresh;
    }
    all
}

fn eval(p: &P, s: &[char], from: Reach) -> Reach {
    if from.is_empty() {
        return from;
    }
    match p {
        P::Text(text) => from
            .into_iter()
            .filter_map(|(i, start)| text_end(text, s, i).map(|j| (j, start)))
            .collect(),
        P::OneOf(set) => step(from, s, |c| set.chars().any(|want| fold(c) == want)),
        P::Class(class) => step(from, s, class),
        P::Seq(parts) => parts.iter().fold(from, |reach, part| eval(part, s, reach)),
        P::Alt(options) => options
            .iter()
            .fold(Vec::new(), |reach, option| merge(reach, eval(option, s, from.clone()))),
        P::Opt(inner) => {
            let more = eval(inner, s, from.clone());
            merge(from, more)
        }
        P::Star(inner) => star(inner, s, from),
        P::Plus(inner) => {
            let once = eval(inner, s, from);
            star(inner, s, once)
        }
        P::NotAhead(class) => from
            .into_iter()
            .filter(|&(i, _)| !s.get(i).is_some_and(|&c| class(c)))
            .collect(),
        P::Start => from.into_iter().filter(|&(i, _)| i == 0).collect(),
        P::End => from.into_iter().filter(|&(i, _)| i == s.len()).collect(),
    }
}

/// Une correspondance COMMENCE-t-elle en `i` ?
pub(super) fn matches_at(p: &P, s: &[char], i: usize) -> bool {
    !eval(p, s, vec![(i, i)]).is_empty()
}

/// Le début de la correspondance la plus à gauche (celle que `replace` de JavaScript remplace).
pub(super) fn leftmost_start(p: &P, s: &[char]) -> Option<usize> {
    let every: Reach = (0..=s.len()).map(|i| (i, i)).collect();
    eval(p, s, every).into_iter().map(|(_, start)| start).min()
}

pub(super) fn test(p: &P, s: &[char]) -> bool {
    leftmost_start(p, s).is_some()
}

pub(super) fn text(t: &'static str) -> P {
    P::Text(t)
}

pub(super) fn seq_of(parts: Vec<P>) -> P {
    P::Seq(parts)
}

pub(super) fn opt(p: P) -> P {
    P::Opt(Box::new(p))
}

pub(super) fn star_of(p: P) -> P {
    P::Star(Box::new(p))
}

pub(super) fn plus(p: P) -> P {
    P::Plus(Box::new(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn une_alternative_qui_aboutit_suffit_et_le_lookahead_en_ecarte() {
        let p = seq_of(vec![
            P::Alt(vec![text("feat"), text("featuring")]),
            P::NotAhead(letter_or_digit),
        ]);
        assert!(matches_at(&p, &chars("featuring x"), 0));
        assert!(matches_at(&p, &chars("feat. x"), 0));
        assert!(!matches_at(&p, &chars("feature"), 0));
    }

    #[test]
    fn une_repetition_essaie_toutes_ses_longueurs() {
        let p = seq_of(vec![
            text("remaster"),
            star_of(P::Class(is_letter)),
            P::NotAhead(letter_or_digit),
        ]);
        assert!(matches_at(&p, &chars("Remasterisé 2010"), 0));
        assert!(!matches_at(&p, &chars("remastered2011"), 0));
        let general = seq_of(vec![star_of(seq_of(vec![text("ab")])), P::End]);
        assert!(matches_at(&general, &chars("ababab"), 0) && !matches_at(&general, &chars("ababa"), 0));
    }

    #[test]
    fn sans_casse_comme_iu() {
        assert!(matches_at(&P::OneOf("ée"), &chars("É"), 0));
        assert!(matches_at(&text("sk"), &chars("ſ\u{212a}"), 0));
        assert!(!matches_at(&text("i"), &chars("\u{130}"), 0));
    }

    #[test]
    fn le_depart_le_plus_a_gauche_et_les_classes_de_javascript() {
        assert!(js_space('\u{feff}') && !js_space('\u{85}'));
        assert!(is_letter('é') && !is_letter('\u{301}') && !is_letter('Ⅻ') && letter_or_digit('Ⅻ'));
        assert_eq!(leftmost_start(&plus(P::Class(js_space)), &chars("ab  c")), Some(2));
        let tail = seq_of(vec![plus(P::Class(js_space)), text("x"), P::End]);
        assert_eq!(leftmost_start(&tail, &chars("a  x")), Some(1));
        assert_eq!(leftmost_start(&tail, &chars("a  x ")), None);
        assert!(test(&P::End, &chars("")) && !test(&seq_of(vec![P::Start, text("b")]), &chars("ab")));
        assert!(matches_at(&opt(text("x")), &chars("y"), 0));
    }

    #[test]
    fn une_longue_suite_de_blancs_reste_lineaire() {
        let spaces = chars(&" ".repeat(20_000));
        let p = seq_of(vec![
            plus(P::Class(js_space)),
            star_of(P::Class(js_space)),
            text("feat"),
            P::End,
        ]);
        assert_eq!(leftmost_start(&p, &spaces), None);
    }
}
