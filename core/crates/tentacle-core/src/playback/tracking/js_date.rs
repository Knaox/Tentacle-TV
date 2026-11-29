//! `Date.parse(texte)` pour le format de date d'ECMAScript (ISO 8601), tel
//! que V8 le lit — c'est ainsi que Jellyfin écrit `LastPlayedDate`
//! (« 2026-10-01T16:21:26.1234567Z »).
//!
//! Fidèle à V8 sur ce format, bizarreries comprises (mesurées sous Node 24) :
//! - une fraction de seconde de n'importe quelle longueur, TRONQUÉE à la
//!   milliseconde — et au-delà de neuf chiffres, lue de travers quand elle
//!   commence par des zéros (« .0009000001 » vaut 9 ms) ;
//! - « 24:00:00 » vaut minuit du lendemain ; le 30 février déborde sur mars ;
//! - `t` et `z` en minuscules ; décalage `±hh:mm` ou `±hhmm` ;
//! - une date seule est en UTC.
//!
//! ⚠️ Deux limites, que Jellyfin ne rencontre pas (il écrit toujours `Z`) :
//! - une date-heure SANS décalage est lue en heure LOCALE par JavaScript ; le
//!   cœur n'a pas de fuseau : elle est lue ici en UTC ;
//! - hors de ce format, V8 retombe sur son analyseur hérité (« 1 oct 2026 »,
//!   « 2026-10-01 16:21:26Z ») ; ici, c'est NaN.

/// La plus grande valeur de temps d'ECMAScript (`TimeClip`), en millisecondes.
const MAX_TIME_MS: f64 = 8.64e15;
const MS_PER_DAY: f64 = 86_400_000.0;

/// `Date.parse(text)` : des millisecondes depuis 1970 (UTC), ou NaN.
pub fn js_date_parse(text: &str) -> f64 {
    parse(text.as_bytes()).map_or(f64::NAN, js_time_clip)
}

/// `TimeClip` : hors de ±8,64e15 ms il n'y a pas de date ; sinon un entier.
pub fn js_time_clip(time: f64) -> f64 {
    if !time.is_finite() || time.abs() > MAX_TIME_MS {
        return f64::NAN;
    }
    // `+ 0.0` : jamais un zéro négatif.
    time.trunc() + 0.0
}

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn at_end(&self) -> bool {
        self.at >= self.bytes.len()
    }

    fn skip(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        if found {
            self.at += 1;
        }
        found
    }

    /// Un nombre : TOUS les chiffres qui se suivent (jamais une partie).
    fn digits(&mut self) -> &'a [u8] {
        let start = self.at;
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.at += 1;
        }
        &self.bytes[start..self.at]
    }

    /// Un nombre d'exactement `length` chiffres.
    fn fixed(&mut self, length: usize) -> Option<i64> {
        let digits = self.digits();
        (digits.len() == length).then(|| numeral(digits))
    }
}

/// La valeur d'un nombre, à la manière de V8 : les zéros de tête sautés, puis
/// neuf chiffres significatifs au plus (les suivants sont ignorés).
fn numeral(digits: &[u8]) -> i64 {
    digits
        .iter()
        .skip_while(|digit| **digit == b'0')
        .take(9)
        .fold(0, |value, digit| value * 10 + i64::from(digit - b'0'))
}

/// La fraction de seconde en millisecondes (`ReadMilliseconds` de V8).
fn milliseconds(digits: &[u8]) -> i64 {
    let value = numeral(digits);
    match digits.len() {
        1 => value * 100,
        2 => value * 10,
        3 => value,
        // Au-delà de trois chiffres : on divise d'après la LONGUEUR (bornée à
        // neuf), zéros de tête compris — d'où la bizarrerie dite en tête.
        length => value / 10_i64.pow(u32::try_from(length.min(9) - 3).unwrap_or(0)),
    }
}

/// Les jours depuis 1970 du jour civil (grégorien proleptique).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn parse(bytes: &[u8]) -> Option<f64> {
    let mut cursor = Cursor { bytes, at: 0 };

    // La date : [±]aaaa(aa)[-mm[-jj]].
    let year = match cursor.peek() {
        Some(sign @ (b'+' | b'-')) => {
            cursor.at += 1;
            let year = cursor.fixed(6)?;
            if sign == b'-' && year == 0 {
                return None;
            }
            if sign == b'-' { -year } else { year }
        }
        _ => cursor.fixed(4)?,
    };
    let mut month = 1;
    let mut day = 1;
    if cursor.skip(b'-') {
        month = cursor.fixed(2).filter(|month| (1..=12).contains(month))?;
        if cursor.skip(b'-') {
            day = cursor.fixed(2).filter(|day| (1..=31).contains(day))?;
        }
    }
    // Un jour au-delà de la fin du mois déborde sur le suivant (`MakeDay`).
    let days = days_from_civil(year, month, 1) + day - 1;
    let date = days as f64 * MS_PER_DAY;
    if cursor.at_end() {
        // Une date seule est en UTC.
        return Some(date);
    }

    // L'heure : Thh:mm[:ss[.fraction]].
    if !matches!(cursor.peek(), Some(b'T' | b't')) {
        return None;
    }
    cursor.at += 1;
    let hour = cursor.fixed(2).filter(|hour| (0..=24).contains(hour))?;
    // « 24:00[:00[.000]] » est permis, aucune autre heure en 24.
    let within_day = |value: &i64| hour < 24 || *value == 0;
    if !cursor.skip(b':') {
        return None;
    }
    let minute = cursor
        .fixed(2)
        .filter(|minute| (0..=59).contains(minute))
        .filter(within_day)?;
    let mut second = 0;
    let mut millisecond = 0;
    if cursor.skip(b':') {
        second = cursor
            .fixed(2)
            .filter(|second| (0..=59).contains(second))
            .filter(within_day)?;
        if cursor.skip(b'.') {
            let fraction = cursor.digits();
            if fraction.is_empty() || !within_day(&numeral(fraction)) {
                return None;
            }
            millisecond = milliseconds(fraction);
        }
    }

    // Le décalage : Z, ±hh:mm ou ±hhmm. Absent : lu en UTC (voir l'en-tête).
    let mut offset_minutes = 0;
    match cursor.peek() {
        Some(b'Z' | b'z') => cursor.at += 1,
        Some(sign @ (b'+' | b'-')) => {
            cursor.at += 1;
            let digits = cursor.digits();
            let (hours, minutes) = match digits.len() {
                4 => (numeral(&digits[..2]), numeral(&digits[2..])),
                2 if cursor.skip(b':') => (numeral(digits), cursor.fixed(2)?),
                _ => return None,
            };
            if !(0..=23).contains(&hours) || !(0..=59).contains(&minutes) {
                return None;
            }
            offset_minutes = (hours * 60 + minutes) * if sign == b'-' { -1 } else { 1 };
        }
        _ => {}
    }
    if !cursor.at_end() {
        return None;
    }
    let time = ((hour * 60 + minute - offset_minutes) * 60 + second) * 1000 + millisecond;
    Some(date + time as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_jellyfin_writes() {
        assert_eq!(js_date_parse("2026-10-01T16:21:26.000Z"), 1_790_871_686_000.0);
        assert_eq!(js_date_parse("2026-10-01T16:21:26.1234567Z"), 1_790_871_686_123.0);
        assert_eq!(js_date_parse("2026-10-01T16:21:26Z"), 1_790_871_686_000.0);
        assert_eq!(js_date_parse("1970-01-01T00:00:00Z"), 0.0);
        assert_eq!(js_date_parse("1969-12-31T23:59:59.999Z"), -1.0);
    }

    #[test]
    fn follows_v8_on_the_edges_of_the_format() {
        let cases: [(&str, f64); 16] = [
            ("2026", 1_767_225_600_000.0),
            ("2026-10", 1_790_812_800_000.0),
            ("2026-10-01", 1_790_812_800_000.0),
            ("2026-10-01T16:21Z", 1_790_871_660_000.0),
            ("2026-10-01T16:21:26.5Z", 1_790_871_686_500.0),
            ("2026-10-01T16:21:26.05Z", 1_790_871_686_050.0),
            ("2026-10-01T16:21:26.0001234567Z", 1_790_871_686_001.0),
            ("2026-10-01T16:21:26.0009000001Z", 1_790_871_686_009.0),
            ("2026-10-01T16:21:26.000+02:00", 1_790_864_486_000.0),
            ("2026-10-01T16:21:26-0530", 1_790_891_486_000.0),
            ("2026-10-01T24:00:00Z", 1_790_899_200_000.0),
            ("2026-02-30", 1_772_409_600_000.0),
            ("2026-10-01t16:21:26z", 1_790_871_686_000.0),
            ("-000001-01-01T00:00:00Z", -62_198_755_200_000.0),
            ("0000-01-01T00:00:00Z", -62_167_219_200_000.0),
            ("+275760-09-13T00:00:00.000Z", 8_640_000_000_000_000.0),
        ];
        for (text, expected) in cases {
            assert_eq!(js_date_parse(text), expected, "{text}");
        }
    }

    #[test]
    fn refuses_what_v8_refuses() {
        for text in [
            "",
            "pas une date",
            "2026-13-01",
            "2026-10-32",
            "2026-10-00",
            "2026-10-01T",
            "2026-10-01T16",
            "2026-10-01T16:21:",
            "2026-10-01T16:21:26.Z",
            "2026-10-01T24:00:01Z",
            "2026-10-01T23:59:60Z",
            "2026-10-01T16:21:26+02",
            "2026-10-01T16:21:26+24:00",
            "2026-10-01T16:21:26Zx",
            "2026-10-01T16:21:26 Z",
            " 2026-10-01T16:21:26Z",
            "-000000-01-01T00:00:00Z",
            "+275760-09-13T00:00:00.001Z",
            "20261001",
        ] {
            assert!(js_date_parse(text).is_nan(), "{text:?}");
        }
    }

    #[test]
    fn a_date_time_without_offset_is_read_as_utc() {
        assert_eq!(js_date_parse("2026-10-01T16:21:26"), 1_790_871_686_000.0);
    }
}
