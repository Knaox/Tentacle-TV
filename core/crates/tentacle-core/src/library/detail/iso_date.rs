//! Une date de Jellyfin (ISO 8601) en millisecondes — ce que `Date.parse`
//! rend pour les formes que Jellyfin écrit : `2026-10-01T20:00:00.0000000Z`,
//! avec ou sans fraction (tronquée à la milliseconde), `Z` ou un décalage
//! `±HH:MM`, ou la date seule. Tout le reste : `None` (`NaN` en JavaScript).
//!
//! ⚠️ Une date-heure SANS fuseau est lue en UTC ; JavaScript la lirait à
//! l'heure locale. Jellyfin n'en écrit pas, et le cœur n'a pas de fuseau.

fn digits(text: &str, len: usize) -> Option<i64> {
    (text.len() == len && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// Les jours depuis 1970-01-01 d'une date du calendrier grégorien.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// Le décalage d'un fuseau (`Z`, `+02:00`, `-0530`, ou rien), en minutes.
fn offset_minutes(zone: &str) -> Option<i64> {
    if zone.is_empty() || zone == "Z" {
        return Some(0);
    }
    let sign = match zone.as_bytes()[0] {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let rest = zone.get(1..)?;
    let (hours, minutes) = match rest.len() {
        5 if rest.as_bytes()[2] == b':' => (rest.get(..2)?, rest.get(3..)?),
        4 => (rest.get(..2)?, rest.get(2..)?),
        _ => return None,
    };
    let (hours, minutes) = (digits(hours, 2)?, digits(minutes, 2)?);
    (hours <= 23 && minutes <= 59).then_some(sign * (hours * 60 + minutes))
}

/// Les millisecondes depuis 1970 (UTC) d'une date ISO 8601 ; `None` : illisible.
pub fn parse_iso_ms(text: &str) -> Option<i64> {
    let (date, time) = match text.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (text, None),
    };
    // Un jour de 1 à 31 dans tous les mois, comme V8 : le 31 avril est le 1er mai.
    let mut parts = date.split('-');
    let (year, month, day) = (
        digits(parts.next()?, 4)?,
        digits(parts.next()?, 2)?,
        digits(parts.next()?, 2)?,
    );
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let day_ms = days_from_civil(year, month, day) * 86_400_000;
    let Some(time) = time else { return Some(day_ms) };
    let zone_at = time.find(['Z', '+', '-']).unwrap_or(time.len());
    let (clock, zone) = time.split_at(zone_at);
    let (clock, fraction) = clock.split_once('.').unwrap_or((clock, ""));
    let mut fields = clock.split(':');
    let hours = digits(fields.next()?, 2)?;
    let minutes = digits(fields.next()?, 2)?;
    let seconds = match fields.next() {
        Some(seconds) => digits(seconds, 2)?,
        None => 0,
    };
    if fields.next().is_some() || hours > 23 || minutes > 59 || seconds > 59 {
        return None;
    }
    if !fraction.bytes().all(|byte| byte.is_ascii_digit()) || (clock.len() < 8 && !fraction.is_empty()) {
        return None;
    }
    // La fraction, tronquée à la milliseconde.
    let millis: i64 = format!("{fraction:0<3}")[..3].parse().ok()?;
    let offset = offset_minutes(zone)?;
    Some(day_ms + ((hours * 60 + minutes - offset) * 60 + seconds) * 1000 + millis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jellyfin_dates_are_read_like_date_parse() {
        assert_eq!(parse_iso_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_iso_ms("2026-10-01T20:00:00.0000000Z"), Some(1_790_884_800_000));
        assert_eq!(parse_iso_ms("2026-10-01T20:00:00.1239999Z"), Some(1_790_884_800_123));
        assert_eq!(parse_iso_ms("2026-10-01T22:00:00+02:00"), Some(1_790_884_800_000));
        assert_eq!(parse_iso_ms("2024-02-29"), Some(1_709_164_800_000));
        assert_eq!(parse_iso_ms("2023-02-29"), Some(1_677_628_800_000));
        assert_eq!(parse_iso_ms("2026-10-01T20:00Z"), Some(1_790_884_800_000));
        assert_eq!(parse_iso_ms("2026-10-01T20:00:00-0530"), Some(1_790_904_600_000));
        assert_eq!(parse_iso_ms("2026-10-01T20Z"), None);
        assert_eq!(parse_iso_ms("2026-13-01"), None);
        assert_eq!(parse_iso_ms("pas une date"), None);
        assert_eq!(parse_iso_ms(""), None);
    }
}
