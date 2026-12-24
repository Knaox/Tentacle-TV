//! La DATE D'EXPIRATION du code de provisionnement. CEF prend un `<input type="datetime-local">`
//! (l'heure de l'APPAREIL) et l'envoie en ISO UTC (`new Date(expiry).toISOString()`) ; GPUI n'a pas
//! de sélecteur de date : un champ « AAAA-MM-JJ HH:MM », lu à l'heure de l'appareil
//! (`device::tz_offset_minutes`), et l'ISO du serveur rendu de même (`isoToLocalInput`).

/// Jours depuis 1970 d'une date civile (Howard Hinnant).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// La date civile d'un nombre de jours depuis 1970.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

fn number(text: &str) -> Option<i64> {
    (!text.is_empty() && text.chars().all(|c| c.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// (ms UTC) d'une date et heure civiles, si elles existent.
fn civil_ms(year: i64, month: i64, day: i64, hour: i64, minute: i64) -> Option<i64> {
    if !(1..=12).contains(&month) || !(0..24).contains(&hour) || !(0..60).contains(&minute) || day < 1 {
        return None;
    }
    let days = days_from_civil(year, month, day);
    // Le 30 février n'existe pas : la date relue doit être celle qu'on a écrite.
    (civil_from_days(days) == (year, month, day)).then_some(((days * 24 + hour) * 60 + minute) * 60_000)
}

fn format_civil(ms: i64, separator: char) -> (String, i64) {
    let minutes = ms.div_euclid(60_000);
    let days = minutes.div_euclid(1440);
    let (year, month, day) = civil_from_days(days);
    let in_day = minutes.rem_euclid(1440);
    (
        format!(
            "{year:04}-{month:02}-{day:02}{separator}{:02}:{:02}",
            in_day / 60,
            in_day % 60
        ),
        in_day,
    )
}

/// « AAAA-MM-JJ HH:MM » (ou `T` au milieu), à l'heure de l'appareil → ISO UTC du serveur.
pub(super) fn local_input_to_iso(text: &str, tz_minutes: i32) -> Option<String> {
    let text = text.trim();
    let (date, time) = text.split_once([' ', 'T'])?;
    let mut date = date.split('-');
    let (year, month, day) = (number(date.next()?)?, number(date.next()?)?, number(date.next()?)?);
    let (hour, minute) = time.trim().split_once(':')?;
    let local = civil_ms(year, month, day, number(hour)?, number(minute)?)?;
    let utc = local - i64::from(tz_minutes) * 60_000;
    Some(format!("{}:00.000Z", format_civil(utc, 'T').0))
}

/// L'ISO du serveur, en millisecondes UTC (à la minute).
pub(super) fn iso_ms(iso: &str) -> Option<i64> {
    let (date, time) = iso.split_once('T')?;
    let mut date = date.split('-');
    let (year, month, day) = (number(date.next()?)?, number(date.next()?)?, number(date.next()?)?);
    let mut clock = time.split(':');
    let (hour, minute) = (number(clock.next()?)?, number(clock.next()?.get(..2)?)?);
    civil_ms(year, month, day, hour, minute)
}

/// L'ISO du serveur → « AAAA-MM-JJ HH:MM » à l'heure de l'appareil ; rien d'illisible : vide.
pub(super) fn iso_to_local_input(iso: &str, tz_minutes: i32) -> String {
    iso_ms(iso)
        .map(|utc| format_civil(utc + i64::from(tz_minutes) * 60_000, ' ').0)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{iso_to_local_input, local_input_to_iso};

    #[test]
    fn the_device_hour_becomes_utc_and_back() {
        // Paris en hiver : +60.
        assert_eq!(
            local_input_to_iso("2026-12-01 10:30", 60).as_deref(),
            Some("2026-12-01T09:30:00.000Z")
        );
        assert_eq!(
            local_input_to_iso("2026-12-01T00:15", 60).as_deref(),
            Some("2026-11-30T23:15:00.000Z")
        );
        assert_eq!(iso_to_local_input("2026-11-30T23:15:00.000Z", 60), "2026-12-01 00:15");
        assert_eq!(iso_to_local_input("2027-03-01T12:00:00Z", -300), "2027-03-01 07:00");
    }

    #[test]
    fn a_date_that_does_not_exist_is_refused() {
        assert_eq!(local_input_to_iso("2026-02-30 10:00", 0), None);
        assert_eq!(local_input_to_iso("2026-13-01 10:00", 0), None);
        assert_eq!(local_input_to_iso("2026-12-01 24:00", 0), None);
        assert_eq!(local_input_to_iso("demain", 0), None);
        assert_eq!(local_input_to_iso("", 0), None);
        assert_eq!(iso_to_local_input("pas une date", 0), "");
    }
}
