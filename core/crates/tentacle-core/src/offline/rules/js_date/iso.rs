//! `new Date(ms).toISOString()` : `AAAA-MM-JJTHH:mm:ss.sssZ`, en UTC — et
//! l'année sur six chiffres signés hors de 0000 à 9999 (`+010000`, `-000001`).

/// Le texte ISO d'un instant ; `None` là où JavaScript lève (`RangeError` :
/// un instant non fini, ou au-delà de ±100 000 000 jours autour de 1970).
pub fn js_date_to_iso_string(ms: f64) -> Option<String> {
    if !ms.is_finite() || ms.abs() > 8.64e15 {
        return None;
    }
    // `new Date(ms)` tronque la fraction ; la borne ci-dessus tient dans un entier.
    #[allow(clippy::cast_possible_truncation)]
    let instant = ms.trunc() as i64;
    let days = instant.div_euclid(86_400_000);
    let in_day = instant.rem_euclid(86_400_000);
    // Le calendrier grégorien depuis un compte de jours (ères de 400 ans, l'année commençant en mars).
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
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let year_text = if (0..=9_999).contains(&year) {
        format!("{year:04}")
    } else {
        format!("{}{:06}", if year < 0 { '-' } else { '+' }, year.abs())
    };
    let (hours, minutes) = (in_day / 3_600_000, in_day / 60_000 % 60);
    let (seconds, millis) = (in_day / 1_000 % 60, in_day % 1_000);
    Some(format!(
        "{year_text}-{month:02}-{day:02}T{hours:02}:{minutes:02}:{seconds:02}.{millis:03}Z"
    ))
}
