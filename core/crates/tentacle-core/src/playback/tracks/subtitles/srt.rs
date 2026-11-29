//! SRT → WebVTT, sans perte : un fichier SubRip n'a ni style ni position à
//! garder, seule sa syntaxe diffère (virgule des millisecondes, pas
//! d'en-tête). Sert au calque du lecteur système quand un sous-titre externe
//! est gardé dans son format d'origine sur l'appareil.
//!
//! Portage à l'identique de `srtToVtt` (`subtitles/srt.ts`, shared). Ses deux
//! expressions, écrites à la main :
//!
//! ```text
//! ligne de temps : /^\s*\d{1,2}:\d{2}:\d{2}[,.]\d{1,3}\s*-->/
//! horodatage     : /(\d{1,2}:\d{2}:\d{2}),(\d{1,3})/g   →   "$1.$2"
//! ```

use super::js_number_parse::leading_digits;
use crate::text::{is_js_whitespace, js_trim};

/// La longueur de `\d{1,2}:\d{2}:\d{2}` en tête du texte : une heure d'un ou
/// deux chiffres (trois : rien), des minutes et des secondes de deux chiffres.
fn clock_prefix(text: &str) -> Option<usize> {
    let hours = leading_digits(text);
    if !(1..=2).contains(&hours) {
        return None;
    }
    let minutes = text[hours..].strip_prefix(':')?;
    if leading_digits(minutes) != 2 {
        return None;
    }
    // Les secondes : deux chiffres AU MOINS — la suite dit si un troisième gêne.
    let seconds = minutes[2..].strip_prefix(':')?;
    (leading_digits(seconds) >= 2).then_some(hours + 6)
}

/// « 00:01:02,500 --> 00:01:04,000 » : une ligne de temps, des blancs tolérés
/// devant et avant la flèche. Quatre chiffres de millisecondes : ce n'en est pas une.
fn is_timing_line(line: &str) -> bool {
    let text = line.trim_start_matches(is_js_whitespace);
    let Some(clock) = clock_prefix(text) else {
        return false;
    };
    let Some(fraction) = text[clock..].strip_prefix([',', '.']) else {
        return false;
    };
    let digits = leading_digits(fraction);
    (1..=3).contains(&digits)
        && fraction[digits..]
            .trim_start_matches(is_js_whitespace)
            .starts_with("-->")
}

/// La virgule de chaque horodatage devient un point, des deux côtés de la flèche.
fn dot_timestamps(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(found) = rest.chars().next() {
        let fraction = clock_prefix(rest).and_then(|clock| {
            let digits = leading_digits(rest[clock..].strip_prefix(',')?);
            (digits > 0).then_some((clock, digits.min(3)))
        });
        // Trouvé : la recherche reprend APRÈS l'horodatage ; sinon au caractère suivant.
        let consumed = match fraction {
            Some((clock, digits)) => {
                out.push_str(&rest[..clock]);
                out.push('.');
                out.push_str(&rest[clock + 1..clock + 1 + digits]);
                clock + 1 + digits
            }
            None => {
                out.push(found);
                found.len_utf8()
            }
        };
        rest = &rest[consumed..];
    }
    out
}

/// Un fichier SubRip en WebVTT : l'en-tête, les horodatages au point, le texte tel quel.
pub fn srt_to_vtt(srt: &str) -> String {
    let text = srt
        .strip_prefix('\u{FEFF}')
        .unwrap_or(srt)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let body = text
        .split('\n')
        .map(|line| {
            if is_timing_line(line) {
                dot_timestamps(line)
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<String>>()
        .join("\n");
    format!("WEBVTT\n\n{}\n", js_trim(&body))
}
