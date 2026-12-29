//! `redactSecrets` (`problems/problemDetails.ts`, shared) : les jetons masqués dans un texte AVANT
//! qu'il soit montré ou copié — paramètres d'adresse, `Token="…"`, en-têtes, « Bearer … ». Les
//! quatre expressions régulières d'origine sont écrites à la main, dans le même ordre, chacune sur ce
//! que la précédente a rendu ; drapeau `i` sans `u` (une lettre ASCII ne rejoint que sa casse ASCII),
//! `\s` = les blancs de JavaScript, `\w` et `\b` ASCII.

use crate::playback::recovery::is_word_byte;
use crate::text::is_js_whitespace;

const MASK: &str = "•••";

/// `text[at..]` commence-t-il par `word` (ASCII), sans égard à la casse ASCII ?
fn starts_ignore_case(text: &str, at: usize, word: &str) -> bool {
    text.as_bytes()
        .get(at..at + word.len())
        .is_some_and(|bytes| bytes.eq_ignore_ascii_case(word.as_bytes()))
}

/// La fin d'une suite d'au moins un caractère que `keep` accepte, à partir de `at`.
fn run_end(text: &str, at: usize, keep: impl Fn(char) -> bool) -> Option<usize> {
    let length: usize = text[at..].chars().take_while(|c| keep(*c)).map(char::len_utf8).sum();
    (length > 0).then_some(at + length)
}

/// La fin des blancs qui commencent à `at` (`\s*`).
fn spaces_end(text: &str, at: usize) -> usize {
    at + text[at..]
        .chars()
        .take_while(|c| is_js_whitespace(*c))
        .map(char::len_utf8)
        .sum::<usize>()
}

/// `\b` devant un caractère de mot : celui d'avant n'en est pas un.
fn boundary_before(text: &str, at: usize) -> bool {
    at == 0 || !is_word_byte(text.as_bytes()[at - 1])
}

/// Applique `rule` à chaque place, de gauche à droite comme `replace(/…/g)` : une place qui rend
/// `(fin, remplacement)` est remplacée et la lecture reprend après elle.
fn replace_all(text: &str, rule: impl Fn(&str, usize) -> Option<(usize, String)>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        if let Some((end, replacement)) = rule(text, at) {
            out.push_str(&replacement);
            at = end;
        } else {
            out.push(c);
            at += c.len_utf8();
        }
    }
    out
}

const SECRET_PARAMS: &[&str] = &[
    "api_key",
    "apikey",
    "api-key",
    "access_token",
    "token",
    "x-emby-token",
    "deviceid",
    "playsessionid",
];

/// `/([?&](?:api_key|…|playsessionid)=)[^&#\s"']+/gi` → `$1•••`.
fn secret_param(text: &str, at: usize) -> Option<(usize, String)> {
    if !matches!(text.as_bytes()[at], b'?' | b'&') {
        return None;
    }
    let name = SECRET_PARAMS
        .iter()
        .find(|name| starts_ignore_case(text, at + 1, name) && text[at + 1 + name.len()..].starts_with('='))?;
    let value = at + 2 + name.len();
    let end = run_end(text, value, |c| {
        !matches!(c, '&' | '#' | '"' | '\'') && !is_js_whitespace(c)
    })?;
    Some((end, format!("{}{MASK}", &text[at..value])))
}

/// `/(Token=")[^"]*(")/gi` → `$1•••$2`.
fn emby_token(text: &str, at: usize) -> Option<(usize, String)> {
    const HEAD: &str = "token=\"";
    if !starts_ignore_case(text, at, HEAD) {
        return None;
    }
    let value = at + HEAD.len();
    let close = value + text[value..].find('"')?;
    Some((close + 1, format!("{}{MASK}\"", &text[at..value])))
}

/// La valeur d'un en-tête : `"[^"]*"`, sinon `[^\s,;]+`.
fn header_value(text: &str, at: usize) -> Option<usize> {
    if text[at..].starts_with('"')
        && let Some(close) = text[at + 1..].find('"')
    {
        return Some(at + 1 + close + 1);
    }
    run_end(text, at, |c| !matches!(c, ',' | ';') && !is_js_whitespace(c))
}

const SECRET_HEADERS: &[&str] = &["x-emby-token", "authorization", "x-mediabrowser-token"];

/// `/\b(x-emby-token|authorization|x-mediabrowser-token)\s*[:=]\s*(?:(?:Bearer|Basic)\s+)?
/// ("[^"]*"|[^\s,;]+)/gi` → `$1: •••`.
fn secret_header(text: &str, at: usize) -> Option<(usize, String)> {
    if !boundary_before(text, at) {
        return None;
    }
    let name = SECRET_HEADERS.iter().find(|name| starts_ignore_case(text, at, name))?;
    let separator = spaces_end(text, at + name.len());
    if !matches!(text.as_bytes().get(separator), Some(b':' | b'=')) {
        return None;
    }
    let value = spaces_end(text, separator + 1);
    // Le schéma (« Bearer », « Basic ») et ses blancs, s'il est suivi d'une valeur ; sinon la valeur
    // part du schéma lui-même (le retour en arrière de l'expression).
    let after_scheme = ["bearer", "basic"]
        .iter()
        .find(|scheme| starts_ignore_case(text, value, scheme))
        .map(|scheme| value + scheme.len())
        .filter(|&end| spaces_end(text, end) > end)
        .and_then(|end| header_value(text, spaces_end(text, end)));
    let end = after_scheme.or_else(|| header_value(text, value))?;
    Some((end, format!("{}: {MASK}", &text[at..at + name.len()])))
}

/// `/\b(Bearer)\s+[\w.~+/=-]+/gi` → `$1 •••`.
fn bearer(text: &str, at: usize) -> Option<(usize, String)> {
    const SCHEME: &str = "bearer";
    if !boundary_before(text, at) || !starts_ignore_case(text, at, SCHEME) {
        return None;
    }
    let spaces = at + SCHEME.len();
    let token = spaces_end(text, spaces);
    if token == spaces {
        return None;
    }
    let end = run_end(text, token, |c| c.is_ascii_alphanumeric() || "_.~+/=-".contains(c))?;
    Some((end, format!("{} {MASK}", &text[at..spaces])))
}

/// `redactSecrets` : le texte, jetons masqués.
pub fn redact_secrets(text: &str) -> String {
    let text = replace_all(text, secret_param);
    let text = replace_all(&text, emby_token);
    let text = replace_all(&text, secret_header);
    replace_all(&text, bearer)
}

const LOOSE_SECRETS: &[&str] = &[
    "access_token",
    "api_key",
    "apikey",
    "password",
    "passwd",
    "secret",
    "token",
    "pwd",
    "pin",
];

/// Un secret écrit en clair (« token=… », « password: … ») : sa valeur masquée.
fn loose_secret(text: &str, at: usize) -> Option<(usize, String)> {
    if !boundary_before(text, at) {
        return None;
    }
    let bytes = text.as_bytes();
    let ends = |end: usize| !bytes.get(end).is_some_and(|byte| is_word_byte(*byte));
    let name = LOOSE_SECRETS
        .iter()
        .find(|name| starts_ignore_case(text, at, name) && ends(at + name.len()))?;
    let separator = spaces_end(text, at + name.len());
    if !matches!(bytes.get(separator), Some(b':' | b'=')) {
        return None;
    }
    let value = spaces_end(text, separator + 1);
    let end = match text[value..].strip_prefix('"').and_then(|rest| rest.find('"')) {
        Some(close) => value + close + 2,
        None => run_end(text, value, |c| !matches!(c, ',' | ';' | '&') && !is_js_whitespace(c))?,
    };
    Some((end, format!("{}{MASK}", &text[at..value])))
}

/// Une adresse perd son hôte, sa requête et son fragment : « https://…/Items/1 ».
fn address(text: &str, at: usize) -> Option<(usize, String)> {
    if !boundary_before(text, at) || !text.as_bytes()[at].is_ascii_alphabetic() {
        return None;
    }
    let scheme = run_end(text, at, |c| c.is_ascii_alphanumeric() || "+.-".contains(c))?;
    if !text[scheme..].starts_with("://") {
        return None;
    }
    let stops = |c: char| matches!(c, '"' | '\'') || is_js_whitespace(c);
    let host = scheme + 3;
    let path = run_end(text, host, |c| !stops(c) && !matches!(c, '/' | '?' | '#'))?;
    let query = run_end(text, path, |c| !stops(c) && !matches!(c, '?' | '#')).unwrap_or(path);
    let end = run_end(text, query, |c| !stops(c)).unwrap_or(query);
    Some((end, format!("{}…{}", &text[at..host], &text[path..query])))
}

/// Un texte libre rendu sûr pour le journal : jetons masqués, adresses dépouillées, une ligne de `max` caractères au plus.
pub(super) fn scrub(text: &str, max: usize) -> String {
    let text = replace_all(&redact_secrets(text), loose_secret);
    let text = replace_all(&text, address);
    let flat = text
        .split(is_js_whitespace)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    flat.chars().take(max - 1).chain(['…']).collect()
}
