//! Les MOTIFS du découpage d'une réplique, écrits à la main (`tags.ts`) :
//!
//! ```text
//! jeton        : /\{[^{}]*\}|<[^<>]*>/g
//! tags ASS     : /^an([1-9])$/  /^a(\d{1,2})$/  /^b(\d+)$/  /^i([01])$/  /^u([01])$/  puis « r… »
//! balises HTML : /^<\/(b|i|u)>$/i  /^<br\s*\/?>$/i  /^<(b|i|u)(?=[>\s.])/i
//! ```
//!
//! Les tags ASS sont sensibles à la casse ; les balises HTML ne le sont pas
//! (casse ASCII seulement : sans le drapeau `u`, « İ » n'est pas un « i »).

use super::tags::SubtitleAnchor;
use crate::playback::tracks::js_text::ascii_at;
use crate::text::{is_js_whitespace, js_trim};

/// Le prochain jeton `{…}` ou `<…>` à partir de `from` : ses bornes en octets.
/// `[^{}]` et `[^<>]` : un ouvrant sans fermant n'est pas un jeton, et la
/// recherche reprend à l'ouvrant suivant (jamais de balayage quadratique).
pub(super) fn next_token(raw: &str, from: usize) -> Option<(usize, usize)> {
    let bytes = raw.as_bytes();
    let mut at = from;
    while let Some(&open) = bytes.get(at) {
        let close = match open {
            b'{' => b'}',
            b'<' => b'>',
            _ => {
                at += 1;
                continue;
            }
        };
        // Les quatre délimiteurs sont ASCII : jamais au milieu d'un caractère UTF-8.
        let stop = bytes[at + 1..].iter().position(|byte| *byte == open || *byte == close);
        match stop {
            Some(offset) if bytes[at + 1 + offset] == close => return Some((at, at + offset + 2)),
            _ => at += 1,
        }
    }
    None
}

/// Les résidus ASS d'un texte : `\N` et `\n` sont des sauts de ligne, `\h` une
/// espace INSÉCABLE (U+00A0, un blanc de JavaScript : rognée en bout de ligne)
/// — `.replace(/\\[Nn]/g, "\n").replace(/\\h/g, "\u00A0")`.
pub(super) fn unescape_ass(run: &str) -> String {
    run.replace("\\N", "\n").replace("\\n", "\n").replace("\\h", "\u{A0}")
}

/// Les entités, décodées APRÈS le retrait des balises ; `&amp;` en DERNIER
/// pour ne pas recréer d'entité (`&amp;lt;` → le texte « &lt; »). `&nbsp;`
/// devient une espace insécable (U+00A0), qui est un blanc de JavaScript.
pub(super) fn decode_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", "\u{A0}")
        .replace("&amp;", "&")
}

/// Ce qu'un tag override ASS change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AssTag {
    Anchor(SubtitleAnchor),
    Bold(bool),
    Italic(bool),
    Underline(bool),
    Reset,
}

fn all_digits(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Un tag override ASS (sans son backslash) : « an8 », « i1 », « pos(960,80) ».
/// `None` : un tag sans effet à l'écran, retiré.
pub(super) fn ass_tag(raw: &str) -> Option<AssTag> {
    let tag = js_trim(raw);
    // `\an` : pavé numérique (7-9 haut, 4-6 milieu, 1-3 bas).
    if let Some(digit @ b'1'..=b'9') = tag.strip_prefix("an").and_then(single_byte) {
        return Some(AssTag::Anchor(match digit {
            b'7'.. => SubtitleAnchor::Top,
            b'4'.. => SubtitleAnchor::Middle,
            _ => SubtitleAnchor::Bottom,
        }));
    }
    let digits_after = |prefix: char| tag.strip_prefix(prefix).filter(|digits| all_digits(digits));
    // `\a` de l'ancien SSA : 1-3 bas, 5-7 haut, 9-11 milieu.
    if let Some(digits) = digits_after('a').filter(|digits| (1..=2).contains(&digits.len())) {
        let value: u32 = digits.parse().unwrap_or(0);
        return Some(AssTag::Anchor(match value {
            9.. => SubtitleAnchor::Middle,
            5.. => SubtitleAnchor::Top,
            _ => SubtitleAnchor::Bottom,
        }));
    }
    // `\b1` : gras ; `\b700` et plus : une graisse « bold » ; `\b0`, `\b400` : normal.
    if let Some(digits) = digits_after('b').filter(|digits| !digits.is_empty()) {
        let value: f64 = digits.parse().unwrap_or(f64::NAN);
        return Some(AssTag::Bold(value == 1.0 || value >= 700.0));
    }
    match tag {
        "i1" => Some(AssTag::Italic(true)),
        "i0" => Some(AssTag::Italic(false)),
        "u1" => Some(AssTag::Underline(true)),
        "u0" => Some(AssTag::Underline(false)),
        _ if tag.starts_with('r') => Some(AssTag::Reset),
        _ => None,
    }
}

/// L'octet d'un texte d'un seul octet.
fn single_byte(text: &str) -> Option<u8> {
    match text.as_bytes() {
        [byte] => Some(*byte),
        _ => None,
    }
}

/// Ce qu'une balise HTML change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HtmlTag {
    Bold(bool),
    Italic(bool),
    Underline(bool),
    LineBreak,
}

fn style_tag(letter: char, on: bool) -> Option<HtmlTag> {
    match letter.to_ascii_lowercase() {
        'b' => Some(HtmlTag::Bold(on)),
        'i' => Some(HtmlTag::Italic(on)),
        'u' => Some(HtmlTag::Underline(on)),
        _ => None,
    }
}

/// `/^<br\s*\/?>$/i`.
fn is_line_break(chars: &[char]) -> bool {
    let Some(mut at) = ascii_at(chars, 0, "<br") else {
        return false;
    };
    while chars.get(at).is_some_and(|found| is_js_whitespace(*found)) {
        at += 1;
    }
    if chars.get(at) == Some(&'/') {
        at += 1;
    }
    chars.get(at) == Some(&'>') && at + 1 == chars.len()
}

/// Une balise `<…>` : `</b>`, `<br/>`, `<i>`, `<b.classe>`, `<u attribut>`.
/// `None` : une balise sans effet à l'écran, retirée.
pub(super) fn html_tag(token: &str) -> Option<HtmlTag> {
    let chars: Vec<char> = token.chars().collect();
    if let ['<', '/', letter, '>'] = chars.as_slice()
        && let Some(closing) = style_tag(*letter, false)
    {
        return Some(closing);
    }
    if is_line_break(&chars) {
        return Some(HtmlTag::LineBreak);
    }
    match chars.as_slice() {
        // `(?=[>\s.])` : la lettre est seule — « <body> » n'est pas un « <b> ».
        ['<', letter, next, ..] if *next == '>' || *next == '.' || is_js_whitespace(*next) => style_tag(*letter, true),
        _ => None,
    }
}
