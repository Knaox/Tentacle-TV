//! Les DATES de Jellyfin ↔ les millisecondes du moteur.
//!
//! Jellyfin écrit ses dates en ISO 8601 UTC, avec une fraction de longueur
//! VARIABLE — sept chiffres quand la milliseconde est nulle, sinon ce que
//! .NET juge utile (`JsonDateTimeConverter`, Jellyfin 10.11.11). Le moteur
//! compte en millisecondes depuis 1970 (flottantes : la fraction est gardée).
//! Aucune horloge ici : ce ne sont que des conversions.

/// Jours depuis 1970-01-01 d'une date civile (calendrier grégorien proleptique).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// La date civile d'un nombre de jours depuis 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn digits(text: &str) -> Option<i64> {
    (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// `2026-11-12T16:00:00.1234567Z` → millisecondes depuis 1970. Rien si la
/// date n'est pas en UTC (`Z`) ou n'a pas cette forme : jamais devinée.
pub fn parse_utc_ms(text: &str) -> Option<f64> {
    let text = text.strip_suffix('Z')?;
    let (date, time) = text.split_once('T')?;
    let mut date = date.splitn(3, '-');
    let (year, month, day) = (digits(date.next()?)?, digits(date.next()?)?, digits(date.next()?)?);
    // Sans point : pas de fraction. Un point SANS chiffre n'est pas une date.
    let (clock, fraction) = match time.split_once('.') {
        Some((clock, fraction)) => (clock, Some(fraction)),
        None => (time, None),
    };
    let mut clock = clock.splitn(3, ':');
    let (hour, minute, second) = (digits(clock.next()?)?, digits(clock.next()?)?, digits(clock.next()?)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let fraction_ms = match fraction {
        None => 0.0,
        // « .1234567 » secondes → 123,4567 ms.
        Some(fraction) => digits(fraction)? as f64 / 10_f64.powi(i32::try_from(fraction.len()).ok()?) * 1_000.0,
    };
    let seconds = days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second;
    Some(seconds as f64 * 1_000.0 + fraction_ms)
}

/// Millisecondes depuis 1970 → `2026-11-12T16:00:00.123Z` (ISO 8601 UTC, à
/// la milliseconde : ce que le serveur relit par `GetDateTime`).
pub fn format_utc_ms(ms: f64) -> String {
    let whole = ms.floor();
    let total_ms = whole as i64;
    let (days, ms_of_day) = (total_ms.div_euclid(86_400_000), total_ms.rem_euclid(86_400_000));
    let (year, month, day) = civil_from_days(days);
    let (hour, minute) = (ms_of_day / 3_600_000, ms_of_day / 60_000 % 60);
    let (second, milli) = (ms_of_day / 1_000 % 60, ms_of_day % 1_000);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milli:03}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jellyfin_dates_are_read_whatever_the_length_of_their_fraction() {
        // 1 794 000 000 000 ms = 2026-11-06T21:20:00Z (vérifié à part : `date -u -r 1794000000`).
        assert_eq!(parse_utc_ms("2026-11-06T21:20:00.0000000Z"), Some(1_794_000_000_000.0));
        assert_eq!(parse_utc_ms("2026-11-06T21:20:00Z"), Some(1_794_000_000_000.0));
        assert_eq!(parse_utc_ms("2026-11-06T21:20:00.25Z"), Some(1_794_000_000_250.0));
        let precise = parse_utc_ms("2026-11-06T21:20:01.1234567Z").unwrap();
        assert!((precise - 1_794_000_001_123.456_7).abs() < 1e-3, "{precise}");
        assert_eq!(parse_utc_ms("1970-01-01T00:00:00.000Z"), Some(0.0));
        assert_eq!(parse_utc_ms("2024-02-29T12:00:00Z"), Some(1_709_208_000_000.0));
    }

    #[test]
    fn what_is_not_a_utc_date_is_never_guessed() {
        for text in [
            "",
            "2026-11-06",
            "2026-11-06T21:20:00",
            "2026-11-06T21:20:00+01:00",
            "2026-13-06T21:20:00Z",
            "x-11-06T21:20:00Z",
            "2026-11-06T21:20:00.Z",
            "2026-11-06T25:00:00Z",
        ] {
            assert_eq!(parse_utc_ms(text), None, "{text}");
        }
    }

    #[test]
    fn a_date_written_here_is_read_back_the_same() {
        for ms in [
            0.0,
            1_794_000_000_000.0,
            1_794_000_001_123.0,
            951_782_400_000.0,
            4_102_444_799_999.0,
        ] {
            let text = format_utc_ms(ms);
            assert_eq!(parse_utc_ms(&text), Some(ms), "{text}");
        }
        // Repères écrits par un autre outil (Python `datetime`), pas par ce module.
        assert_eq!(format_utc_ms(1_794_000_000_250.9), "2026-11-06T21:20:00.250Z");
        assert_eq!(format_utc_ms(951_782_400_000.0), "2000-02-29T00:00:00.000Z");
        assert_eq!(format_utc_ms(4_102_444_799_999.0), "2099-12-31T23:59:59.999Z");
    }
}
