//! Les PAGES d'une liste : curseur opaque (un rang en base 36), bornes —
//! `view/viewContext.ts` du serveur. Le client ne lit jamais un curseur : il
//! le redonne.

use serde_json::Value;

use crate::octave::js::base36;

/// Le rang de départ d'un curseur ; 0 s'il est absent ou illisible.
pub fn parse_cursor(cursor: Option<&str>) -> usize {
    let Some(cursor) = cursor
        .filter(|c| (1..=8).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()))
    else {
        return 0;
    };
    usize::from_str_radix(cursor, 36).unwrap_or(0)
}

/// Le curseur de la page suivante ; `None` à la fin.
pub fn next_cursor(offset: usize, taken: usize, total: usize) -> Option<String> {
    (offset + taken < total).then(|| base36((offset + taken) as u64))
}

/// La taille d'une page : `fallback` si elle est absente ou illisible, `max` au plus.
pub fn clamp_limit(value: Option<&Value>, fallback: usize, max: usize) -> usize {
    let number = match value {
        Some(Value::String(text)) => Some(crate::text::js_parse_int_or_zero(text) as f64).filter(|n| *n != 0.0),
        Some(Value::Number(number)) => number.as_f64(),
        _ => None,
    };
    match number {
        Some(n) if n.is_finite() && n > 0.0 => (n.floor() as usize).min(max),
        _ => fallback,
    }
}
