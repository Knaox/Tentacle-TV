//! LES DURÉES ET LES TAILLES ÉCRITES : « 1 h 05 », « Prêt dans 12 min », « 4,8 Go », « 3,1 Mo/s ». Une durée s'écrivait à
//! quatre endroits du mobile, une taille à trois ; les unités sont les mêmes dans les deux langues, sauf « Go » et
//! « Mo » (« GB » et « MB » en anglais).
//!
//! Une durée se compte en MINUTES, arrondies : à la seconde près, celle d'un transfert serait fausse dès la seconde
//! suivante.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::when::is_french;

/// Une façon d'écrire une durée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DurationStyle {
    /// La longueur d'un titre, ou ce qu'il en reste : « 48 min », « 2 h », « 1 h 05 ».
    Length,
    /// La même, où l'heure ronde garde ses minutes : « 48 min », « 2 h 00 », « 1 h 05 ».
    LengthPadded,
    /// Une attente : « moins d'une minute », « 12 min », « 1 h 05 min ».
    Wait,
    /// Un délai choisi : « 5 min », « 1 h », « 1 h 5 min » ; jamais zéro.
    Delay,
}

/// Une durée, écrite ; `None` : elle ne se compte pas (négative, inconnue).
pub fn duration_text(ms: f64, lang: &str, style: DurationStyle) -> Option<String> {
    if !ms.is_finite() || ms < 0.0 {
        return None;
    }
    // Au-delà de ce que tient un entier, `as` sature.
    #[allow(clippy::cast_possible_truncation)]
    let total = (ms / 60_000.0).round() as i64;
    let total = if style == DurationStyle::Delay {
        total.max(1)
    } else {
        total
    };
    let (hours, minutes) = (total / 60, total % 60);
    Some(match (style, hours, minutes) {
        (DurationStyle::Wait, 0, 0) if is_french(lang) => "moins d'une minute".to_owned(),
        (DurationStyle::Wait, 0, 0) => "under a minute".to_owned(),
        (_, 0, minutes) => format!("{minutes} min"),
        (DurationStyle::Length | DurationStyle::Delay, hours, 0) => format!("{hours} h"),
        (DurationStyle::Length | DurationStyle::LengthPadded, hours, minutes) => format!("{hours} h {minutes:02}"),
        (DurationStyle::Wait, hours, minutes) => format!("{hours} h {minutes:02} min"),
        (DurationStyle::Delay, hours, minutes) => format!("{hours} h {minutes} min"),
    })
}

const MB: f64 = 1024.0 * 1024.0;
const GB: f64 = MB * 1024.0;

/// Une taille telle qu'on la lit : « 1,4 Go », « 820 Mo » (« 1.4 GB » en anglais) ; jamais moins d'un mégaoctet.
pub fn size_text(bytes: i64, lang: &str) -> String {
    #[allow(clippy::cast_precision_loss)]
    let value = bytes.max(0) as f64;
    let english = lang.starts_with("en");
    if value < GB {
        let mb = (value / MB).round().max(1.0);
        return format!("{mb} {}", if english { "MB" } else { "Mo" });
    }
    let gb = format!("{:.1}", value / GB);
    let gb = if english { gb } else { gb.replace('.', ",") };
    format!("{gb} {}", if english { "GB" } else { "Go" })
}

/// Une taille qu'on ne connaît peut-être pas : « Taille inconnue ».
pub fn size_or_unknown(bytes: Option<i64>, lang: &str) -> String {
    match bytes.filter(|bytes| *bytes >= 0) {
        Some(bytes) => size_text(bytes, lang),
        None if lang.starts_with("en") => "Unknown size".to_owned(),
        None => "Taille inconnue".to_owned(),
    }
}

/// Un débit : « 3 Mo/s » ; `None` tant que rien n'avance.
pub fn rate_text(bytes_per_second: Option<f64>, lang: &str) -> Option<String> {
    let rate = bytes_per_second.filter(|rate| rate.is_finite() && *rate > 0.0)?;
    #[allow(clippy::cast_possible_truncation)]
    Some(format!("{}/s", size_text(rate as i64, lang)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use DurationStyle::{Delay, Length, LengthPadded, Wait};

    const MINUTE: f64 = 60_000.0;

    fn said(minutes: f64, style: DurationStyle) -> String {
        duration_text(minutes * MINUTE, "fr", style).expect("une durée")
    }

    #[test]
    fn a_title_says_its_length_and_a_round_hour_stays_short() {
        assert_eq!(
            [48.0, 60.0, 65.0, 120.0].map(|minutes| said(minutes, Length)),
            ["48 min", "1 h", "1 h 05", "2 h"]
        );
        assert_eq!(said(120.0, LengthPadded), "2 h 00");
        // Arrondie AVANT d'être coupée en heures : jamais « 1 h 60 ».
        assert_eq!(said(119.7, Length), "2 h");
    }

    #[test]
    fn a_wait_never_pretends_to_know_the_seconds() {
        assert_eq!(
            [0.2, 12.4, 65.0, 120.0].map(|minutes| said(minutes, Wait)),
            ["moins d'une minute", "12 min", "1 h 05 min", "2 h 00 min"]
        );
        assert_eq!(duration_text(0.0, "en", Wait).as_deref(), Some("under a minute"));
        assert_eq!(
            [0.0, 60.0, 65.0].map(|minutes| said(minutes, Delay)),
            ["1 min", "1 h", "1 h 5 min"]
        );
        assert_eq!(duration_text(f64::NAN, "fr", Wait), None);
        assert_eq!(duration_text(-1.0, "fr", Length), None);
    }

    #[test]
    fn a_size_and_a_rate_are_said_in_the_language_of_the_app() {
        let film = 5_153_960_755;
        assert_eq!(
            (size_text(film, "fr"), size_text(film, "en")),
            ("4,8 Go".into(), "4.8 GB".into())
        );
        assert_eq!(size_text(12, "fr"), "1 Mo");
        assert_eq!(size_or_unknown(None, "fr"), "Taille inconnue");
        assert_eq!(size_or_unknown(Some(-1), "en"), "Unknown size");
        assert_eq!(rate_text(Some(3.0 * 1024.0 * 1024.0), "fr").as_deref(), Some("3 Mo/s"));
        assert_eq!(rate_text(Some(0.0), "fr"), None);
        assert_eq!(rate_text(None, "fr"), None);
    }
}
