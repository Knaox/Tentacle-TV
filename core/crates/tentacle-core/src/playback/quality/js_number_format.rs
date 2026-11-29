//! Écrire un nombre à décimales FIXES, comme JavaScript : `toFixed`, et
//! `Intl.NumberFormat` avec `minimumFractionDigits = maximumFractionDigits`.
//!
//! Les deux n'arrondissent pas la même chose (mesuré sur Node 24) :
//! - `toFixed` arrondit la valeur EXACTE du flottant : `(1.45).toFixed(1)`
//!   rend « 1.4 » (1,45 s'écrit 1,4499999…) ;
//! - `Intl.NumberFormat` arrondit son écriture la plus courte : « 1,5 ».
//!
//! Dans les deux cas la demie s'écarte de zéro.
//!
//! `Intl` : le cœur ne connaît que les langues de l'interface, le français et
//! l'anglais, avec les usages de leurs régions (relevés sur Node 24, CLDR 48 :
//! « 6,4 » et l'espace fine insécable en France, l'espace insécable au
//! Canada, l'apostrophe en Suisse…). Toute autre langue s'écrit à l'anglaise
//! (« 6.4 », « 1,234.5 ») — y compris l'absence de langue, que JavaScript lit
//! comme « celle du système ». Seuls les chiffres latins sont écrits.

use crate::playback::js_number::js_number_string;

/// Les chiffres d'un nombre positif fini : partie entière, partie décimale.
struct Decimal {
    whole: String,
    fraction: String,
}

/// L'écriture décimale EXACTE d'un flottant (au plus 1074 décimales).
fn exact_decimal(magnitude: f64) -> Decimal {
    let text = format!("{magnitude:.1100}");
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    Decimal {
        whole: whole.to_owned(),
        fraction: fraction.to_owned(),
    }
}

/// L'écriture décimale la plus COURTE qui redonne le flottant, sans exposant.
fn shortest_decimal(magnitude: f64) -> Decimal {
    // `{:e}` rend les chiffres les plus courts : « d.ddde±x ».
    let scientific = format!("{magnitude:e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let point = exponent.parse::<i64>().unwrap_or(0) + 1;
    let count = i64::try_from(digits.len()).unwrap_or(i64::MAX);
    let zeros = |length: i64| "0".repeat(usize::try_from(length).unwrap_or(0));
    if point <= 0 {
        return Decimal {
            whole: "0".to_owned(),
            fraction: format!("{}{digits}", zeros(-point)),
        };
    }
    if point >= count {
        return Decimal {
            whole: format!("{digits}{}", zeros(point - count)),
            fraction: String::new(),
        };
    }
    let (whole, fraction) = digits.split_at(usize::try_from(point).unwrap_or(0));
    Decimal {
        whole: whole.to_owned(),
        fraction: fraction.to_owned(),
    }
}

/// Arrondit à `digits` décimales, la demie vers le haut ; rend les chiffres
/// de la partie entière et ceux de la partie décimale.
fn round_half_up(decimal: &Decimal, digits: usize) -> (String, String) {
    let mut all: Vec<u8> = decimal.whole.bytes().collect();
    let whole_length = all.len();
    let padded = decimal.fraction.bytes().chain(std::iter::repeat(b'0'));
    all.extend(padded.take(digits + 1));
    let round_up = all.pop().is_some_and(|next| next >= b'5');
    if round_up {
        let mut at = all.len();
        loop {
            if at == 0 {
                all.insert(0, b'1');
                break;
            }
            at -= 1;
            if all[at] == b'9' {
                all[at] = b'0';
            } else {
                all[at] += 1;
                break;
            }
        }
    }
    let whole_length = whole_length + (all.len() - (whole_length + digits));
    let text: String = all.into_iter().map(char::from).collect();
    let (whole, fraction) = text.split_at(whole_length);
    (whole.to_owned(), fraction.to_owned())
}

/// `value.toFixed(digits)`.
pub fn js_to_fixed(value: f64, digits: usize) -> String {
    if !value.is_finite() || value.abs() >= 1e21 {
        return js_number_string(value);
    }
    let (whole, fraction) = round_half_up(&exact_decimal(value.abs()), digits);
    // `-0` n'est pas « < 0 » : il s'écrit sans signe.
    let sign = if value < 0.0 { "-" } else { "" };
    if digits == 0 {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{fraction}")
    }
}

/// Les signes d'une langue : la virgule, le séparateur des milliers, et le
/// groupement indien (trois chiffres, puis par deux).
struct Marks {
    decimal: char,
    group: char,
    indian: bool,
}

const fn marks(group: char, decimal: char) -> Marks {
    Marks {
        decimal,
        group,
        indian: false,
    }
}

/// La langue (et ses codes ISO 639-2, que JavaScript ramène à « fr » et
/// « en ») puis la région, si elle suit DIRECTEMENT la langue : une écriture
/// entre les deux (« en-Latn-IN ») ramène aux usages de la langue seule.
fn marks_of(locale: Option<&str>) -> Marks {
    let mut parts = locale.unwrap_or("").split('-');
    let language = parts.next().unwrap_or("").to_ascii_lowercase();
    let region = parts
        .next()
        .filter(|part| part.len() == 2)
        .map(str::to_ascii_uppercase)
        .unwrap_or_default();
    match (language.as_str(), region.as_str()) {
        ("fr" | "fra" | "fre", "CA") => marks('\u{A0}', ','),
        ("fr" | "fra" | "fre", "CH") => marks('\'', ','),
        ("fr" | "fra" | "fre", "LU" | "MA") => marks('.', ','),
        ("fr" | "fra" | "fre", _) => marks('\u{202F}', ','),
        ("en" | "eng", "AT" | "BE" | "DE" | "DK" | "ES" | "ID" | "IT" | "NL" | "PL" | "RO" | "SI") => marks('.', ','),
        ("en" | "eng", "CZ" | "EE" | "FI" | "HU" | "LT" | "LV" | "NO" | "PT" | "SE" | "SK" | "UA" | "ZA") => {
            marks('\u{A0}', ',')
        }
        ("en" | "eng", "FR" | "GE") => marks('\u{202F}', ','),
        ("en" | "eng", "CH") => marks('\'', '.'),
        ("en" | "eng", "IN") => Marks {
            indian: true,
            ..marks(',', '.')
        },
        _ => marks(',', '.'),
    }
}

/// Les milliers séparés : par trois, ou à l'indienne (les trois derniers, puis par deux).
fn grouped(whole: &str, marks: &Marks) -> String {
    let mut out = String::new();
    for (index, digit) in whole.chars().enumerate() {
        let left = whole.len() - index;
        let boundary = if marks.indian {
            left == 3 || (left > 3 && (left - 3).is_multiple_of(2))
        } else {
            left.is_multiple_of(3)
        };
        if index > 0 && boundary {
            out.push(marks.group);
        }
        out.push(digit);
    }
    out
}

/// `new Intl.NumberFormat(locale, { minimumFractionDigits: digits,
/// maximumFractionDigits: digits }).format(value)` — pour une balise de langue
/// bien formée (cf. `js_locale_tag`).
pub fn js_intl_fixed(value: f64, locale: Option<&str>, digits: usize) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    // Un zéro négatif garde son signe, contrairement à `toFixed`.
    let sign = if value.is_sign_negative() { "-" } else { "" };
    if value.is_infinite() {
        return format!("{sign}∞");
    }
    let marks = marks_of(locale);
    let (whole, fraction) = round_half_up(&shortest_decimal(value.abs()), digits);
    let grouped = grouped(&whole, &marks);
    if digits == 0 {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}{}{fraction}", marks.decimal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_fixed_rounds_the_exact_value_and_a_tie_goes_up() {
        let cases: [(f64, usize, &str); 14] = [
            (6.4, 1, "6.4"),
            (1.45, 1, "1.4"),
            (1.55, 1, "1.6"),
            (0.25, 1, "0.3"),
            (0.95, 1, "0.9"),
            (9.95, 1, "9.9"),
            (2.5, 0, "3"),
            (0.5, 0, "1"),
            (14.2, 0, "14"),
            (1234.5, 0, "1235"),
            (-6.45, 1, "-6.5"),
            (-0.0, 1, "0.0"),
            (-0.04, 1, "-0.0"),
            (1e-7, 1, "0.0"),
        ];
        for (value, digits, expected) in cases {
            assert_eq!(js_to_fixed(value, digits), expected, "{value}");
        }
        assert_eq!(js_to_fixed(1e21, 1), "1e+21");
        assert_eq!(js_to_fixed(f64::NAN, 1), "NaN");
        assert_eq!(js_to_fixed(f64::NEG_INFINITY, 0), "-Infinity");
    }

    #[test]
    fn intl_rounds_the_shortest_writing_and_speaks_french_or_english() {
        let cases: [(f64, &str, usize, &str); 12] = [
            (6.4, "fr", 1, "6,4"),
            (6.4, "en", 1, "6.4"),
            (1.45, "en", 1, "1.5"),
            (0.95, "fr-FR", 1, "1,0"),
            (9.95, "en-US", 1, "10.0"),
            (14.2, "fr", 0, "14"),
            (1234.5, "fr", 1, "1\u{202F}234,5"),
            (1234.5, "en-GB", 1, "1,234.5"),
            (1_234_567.5, "FR", 0, "1\u{202F}234\u{202F}568"),
            (-6.45, "fr", 1, "-6,5"),
            (-0.0, "en", 1, "-0.0"),
            (1e21, "en", 1, "1,000,000,000,000,000,000,000.0"),
        ];
        for (value, locale, digits, expected) in cases {
            assert_eq!(
                js_intl_fixed(value, Some(locale), digits),
                expected,
                "{value} en {locale}"
            );
        }
        assert_eq!(js_intl_fixed(1.5, Some("fra"), 1), "1,5");
        // Les régions, relevées sur Node 24 (CLDR 48).
        let regional: [(&str, &str); 12] = [
            ("fr-CA", "1\u{A0}234\u{A0}567,5"),
            ("fr-CH", "1'234'567,5"),
            ("fr-LU", "1.234.567,5"),
            ("fr-BE", "1\u{202F}234\u{202F}567,5"),
            ("en-DE", "1.234.567,5"),
            ("en-ZA", "1\u{A0}234\u{A0}567,5"),
            ("en-FR", "1\u{202F}234\u{202F}567,5"),
            ("en-CH", "1'234'567.5"),
            ("en-IN", "12,34,567.5"),
            ("en-Latn-IN", "1,234,567.5"),
            ("eng-de-1996", "1.234.567,5"),
            ("de-DE", "1,234,567.5"),
        ];
        for (locale, expected) in regional {
            assert_eq!(js_intl_fixed(1_234_567.5, Some(locale), 1), expected, "{locale}");
        }
        assert_eq!(js_intl_fixed(1.5, None, 1), "1.5");
        assert_eq!(js_intl_fixed(f64::NAN, Some("fr"), 1), "NaN");
        assert_eq!(js_intl_fixed(f64::NEG_INFINITY, Some("fr"), 0), "-∞");
    }
}
