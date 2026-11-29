//! `Date.parse` pour le format de date d'ECMAScript (ISO 8601 simplifié) —
//! celui de `toISOString()`, le seul que le serveur Tentacle et Jellyfin
//! émettent. Rend des millisecondes UTC depuis 1970, ou rien (`NaN`).
//!
//! ⚠️ Deux écarts ASSUMÉS avec JavaScript, dits dans le rapport de l'axe :
//! - une date-heure SANS fuseau (`2026-11-12T10:00`) est en heure LOCALE en
//!   JavaScript ; le cœur n'a pas de fuseau : elle n'est pas lue (rien) ;
//! - les formats « hérités » (`Nov 12 2026`, `12/11/2026`) que chaque moteur
//!   JavaScript lit à sa façon ne sont pas lus.

const DAY_MS: i64 = 86_400_000;

/// Les jours écoulés depuis 1970-01-01 (calendrier grégorien proleptique).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// Exactement `count` chiffres en tête de `text` → (valeur, reste).
fn digits(text: &str, count: usize) -> Option<(i64, &str)> {
    let head = text.get(..count)?;
    if !head.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some((head.parse().ok()?, &text[count..]))
}

/// `YYYY`, `+YYYYYY` ou `-YYYYYY` (l'année -000000 n'existe pas).
fn year(text: &str) -> Option<(i64, &str)> {
    match text.as_bytes().first()? {
        b'+' => digits(&text[1..], 6),
        b'-' => digits(&text[1..], 6)
            .filter(|(value, _)| *value != 0)
            .map(|(value, rest)| (-value, rest)),
        _ => digits(text, 4),
    }
}

/// `HH:mm[:ss[.s+]]` → (millisecondes dans le jour, reste).
fn time_of_day(text: &str) -> Option<(i64, &str)> {
    let (hours, rest) = digits(text, 2)?;
    let (minutes, mut rest) = digits(rest.strip_prefix(':')?, 2)?;
    let mut seconds = 0;
    let mut millis = 0;
    if let Some(after) = rest.strip_prefix(':') {
        (seconds, rest) = digits(after, 2)?;
        if let Some(fraction) = rest.strip_prefix('.') {
            let length = fraction.bytes().take_while(u8::is_ascii_digit).count();
            if length == 0 {
                return None;
            }
            // Au-delà de la milliseconde, les chiffres sont ignorés (tronqués).
            let kept = format!("{:0<3}", &fraction[..length.min(3)]);
            millis = kept.parse().ok()?;
            rest = &fraction[length..];
        }
    }
    let end_of_day = hours == 24 && minutes == 0 && seconds == 0 && millis == 0;
    if (hours > 23 && !end_of_day) || minutes > 59 || seconds > 59 {
        return None;
    }
    Some((((hours * 60 + minutes) * 60 + seconds) * 1000 + millis, rest))
}

/// `Z` ou `±HH:mm` (V8 lit aussi `z` et `±HHmm`) → le décalage en
/// millisecondes ; rien : pas de fuseau.
fn offset(text: &str) -> Option<i64> {
    if text.eq_ignore_ascii_case("z") {
        return Some(0);
    }
    let sign = match text.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let (hours, rest) = digits(&text[1..], 2)?;
    let (minutes, rest) = digits(rest.strip_prefix(':').unwrap_or(rest), 2)?;
    (rest.is_empty() && hours <= 23 && minutes <= 59).then_some(sign * (hours * 60 + minutes) * 60_000)
}

/// `Date.parse(text)` pour le format ISO ; rien pour ce que JavaScript rend `NaN`.
pub fn js_date_parse(text: &str) -> Option<i64> {
    if !text.is_ascii() {
        return None;
    }
    let (year, mut rest) = year(text)?;
    let mut month = 1;
    let mut day = 1;
    if let Some(after) = rest.strip_prefix('-') {
        (month, rest) = digits(after, 2)?;
        if let Some(after) = rest.strip_prefix('-') {
            (day, rest) = digits(after, 2)?;
        }
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let date = days_from_civil(year, month, day) * DAY_MS;
    if rest.is_empty() {
        // Une date seule est en UTC.
        return Some(date);
    }
    let (time, zone) = time_of_day(rest.strip_prefix(['T', 't'])?)?;
    Some(date + time - offset(zone)?)
}

/// Le jour civil (année, mois, jour) d'un nombre de jours depuis 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

/// `new Date(ms).toISOString()` — `2026-11-12T15:00:00.000Z`. Hors des années
/// 0000 à 9999 (JavaScript y écrit une année à six chiffres signée) : rien.
pub fn js_to_iso_string(ms: i64) -> Option<String> {
    let (year, month, day) = civil_from_days(ms.div_euclid(DAY_MS));
    if !(0..=9999).contains(&year) {
        return None;
    }
    let in_day = ms.rem_euclid(DAY_MS);
    let (hours, minutes) = (in_day / 3_600_000, in_day / 60_000 % 60);
    let (seconds, millis) = (in_day / 1000 % 60, in_day % 1000);
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{hours:02}:{minutes:02}:{seconds:02}.{millis:03}Z"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_to_iso_string_writes() {
        assert_eq!(js_date_parse("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(js_date_parse("2026-11-12T15:00:59.506Z"), Some(1_794_495_659_506));
        assert_eq!(js_date_parse("2026-11-12T16:00:59+01:00"), Some(1_794_495_659_000));
        assert_eq!(js_date_parse("2026-11-12"), Some(1_794_441_600_000));
    }

    #[test]
    fn writes_what_to_iso_string_writes() {
        for text in [
            "1970-01-01T00:00:00.000Z",
            "2026-11-12T15:00:59.506Z",
            "1969-12-31T23:59:59.999Z",
            "2000-02-29T12:00:00.000Z",
        ] {
            let ms = js_date_parse(text).expect("une date ISO");
            assert_eq!(js_to_iso_string(ms).as_deref(), Some(text));
        }
    }

    #[test]
    fn refuses_what_it_cannot_place_in_time() {
        for text in [
            "",
            "demain",
            "2026-13-01",
            "2026-11-12T10:00",
            "2026-11-12T25:00:00Z",
            "2026-11-12T10:00:00.Z",
        ] {
            assert_eq!(js_date_parse(text), None, "{text}");
        }
    }
}
