//! La ligne de temps d'une réplique WebVTT : ses horodatages, et l'ancrage
//! que disent ses réglages (`vtt.ts`, shared).

use super::js_number_parse::{js_parse_float, leading_digits};
use super::tags::SubtitleAnchor;
use crate::playback::trickplay::js_string_to_number;
use crate::text::{is_js_whitespace, js_trim};

/// `HH:MM:SS.mmm` ou `MM:SS.mmm`, en secondes ; tolère la virgule décimale
/// (résidu SRT). NaN : rien de lisible. Heures et minutes se lisent par
/// `Number` (un littéral entier), les secondes par `parseFloat` (un préfixe).
pub(super) fn parse_timestamp(timestamp: &str) -> f64 {
    let parts: Vec<&str> = js_trim(timestamp).split(':').collect();
    let seconds = |text: &str| js_parse_float(&text.replacen(',', ".", 1));
    match parts.as_slice() {
        [hours, minutes, rest] => {
            js_string_to_number(hours) * 3600.0 + js_string_to_number(minutes) * 60.0 + seconds(rest)
        }
        [minutes, rest] => js_string_to_number(minutes) * 60.0 + seconds(rest),
        _ => f64::NAN,
    }
}

/// `-?\d+(?:\.\d+)?%` en tête du texte : le nombre, sans son « % ».
fn percentage_prefix(text: &str) -> Option<&str> {
    let sign = usize::from(text.starts_with('-'));
    let whole = leading_digits(&text[sign..]);
    if whole == 0 {
        return None;
    }
    let mut end = sign + whole;
    if let Some(fraction) = text[end..].strip_prefix('.') {
        let digits = leading_digits(fraction);
        // « 10.% » : la fraction ne se lit pas, et « . » n'est pas « % ».
        if digits > 0 && fraction[digits..].starts_with('%') {
            end += 1 + digits;
        }
    }
    text[end..].starts_with('%').then(|| &text[..end])
}

/// Le premier `line:NN%` des réglages — `/(?:^|\s)line:(-?\d+(?:\.\d+)?)%/`.
fn line_percentage(settings: &str) -> Option<f64> {
    settings
        .match_indices("line:")
        .filter(|(at, _)| settings[..*at].chars().next_back().is_none_or(is_js_whitespace))
        .find_map(|(at, found)| percentage_prefix(&settings[at + found.len()..]))
        .and_then(|number| number.parse::<f64>().ok())
}

/// Les réglages qui suivent l'horodatage de fin : seul `line:NN%` est lu
/// (position verticale de la boîte) ; les index de ligne signés, `align:`,
/// `position:`… sont ignorés. `None` : le bas de l'écran, l'ancrage par défaut.
pub(super) fn anchor_from_settings(settings: &str) -> Option<SubtitleAnchor> {
    let percentage = line_percentage(settings)?;
    if percentage < 40.0 {
        Some(SubtitleAnchor::Top)
    } else if percentage <= 60.0 {
        Some(SubtitleAnchor::Middle)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timestamp_has_hours_or_not_and_a_dot_or_a_comma() {
        assert_eq!(parse_timestamp("00:00:01.000"), 1.0);
        assert_eq!(parse_timestamp("01:02:03,500"), 3723.5);
        assert_eq!(parse_timestamp(" 01:05.500 "), 65.5);
        assert_eq!(parse_timestamp("100:00:00.000"), 360_000.0);
        // Les secondes se lisent par préfixe, les heures par littéral entier.
        assert_eq!(parse_timestamp("00:00:02.9996"), 2.9996);
        assert_eq!(parse_timestamp("00:00:05abc"), 5.0);
        assert_eq!(parse_timestamp("0x1:00:00"), 3600.0);
        assert_eq!(parse_timestamp(":01:00"), 60.0);
        assert_eq!(parse_timestamp("00:00:,5"), 0.5);
        for unreadable in ["", "12", "a:00:01", "00:00:", "1:2:3:4", "00:xx:01", "00:00:x5"] {
            assert!(parse_timestamp(unreadable).is_nan(), "{unreadable:?}");
        }
    }

    #[test]
    fn only_a_line_percentage_anchors_the_cue() {
        assert_eq!(anchor_from_settings("line:10%"), Some(SubtitleAnchor::Top));
        assert_eq!(
            anchor_from_settings("align:middle line:50%"),
            Some(SubtitleAnchor::Middle)
        );
        assert_eq!(anchor_from_settings("line:39.99%"), Some(SubtitleAnchor::Top));
        assert_eq!(anchor_from_settings("line:60%"), Some(SubtitleAnchor::Middle));
        assert_eq!(anchor_from_settings("line:-5%"), Some(SubtitleAnchor::Top));
        assert_eq!(anchor_from_settings("line:90%"), None);
        // Un index de ligne (sans « % »), un autre réglage, un mot collé : rien.
        for ignored in [
            "",
            "line:1",
            "position:10%",
            "xline:10%",
            "line:10.%",
            "line:%",
            "line: 10%",
        ] {
            assert_eq!(anchor_from_settings(ignored), None, "{ignored:?}");
        }
        // Le PREMIER `line:` lisible décide, même s'il dit « en bas ».
        assert_eq!(anchor_from_settings("line:90% line:10%"), None);
        assert_eq!(anchor_from_settings("line:x line:10%"), Some(SubtitleAnchor::Top));
    }
}
