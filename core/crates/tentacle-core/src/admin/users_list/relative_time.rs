//! « il y a 3 heures », « hier », « maintenant » — `relativeTime` de
//! `userListModel.ts` (`Intl.RelativeTimeFormat`, `numeric: "auto"`), écrit
//! ici en français et en anglais : l'unité la plus grande atteinte, arrondie.

const SECOND: i64 = 1000;
const STEPS: [(Unit, i64); 6] = [
    (Unit::Year, 365 * 24 * 3600 * SECOND),
    (Unit::Month, 30 * 24 * 3600 * SECOND),
    (Unit::Week, 7 * 24 * 3600 * SECOND),
    (Unit::Day, 24 * 3600 * SECOND),
    (Unit::Hour, 3600 * SECOND),
    (Unit::Minute, 60 * SECOND),
];

#[derive(Clone, Copy)]
enum Unit {
    Year,
    Month,
    Week,
    Day,
    Hour,
    Minute,
}

/// Le temps écoulé depuis `at` (ms UTC), dit dans la langue (`fr`, sinon l'anglais).
/// Une date dans le futur (horloges décalées) vaut « maintenant ».
pub fn relative_time(at: i64, now: i64, locale: &str) -> String {
    let elapsed = (now - at).max(0);
    let french = locale.to_ascii_lowercase().starts_with("fr");
    for (unit, size) in STEPS {
        if elapsed >= size {
            // `Math.round` : la moitié monte.
            let count = (elapsed * 2 + size) / (size * 2);
            return if french {
                french_ago(unit, count)
            } else {
                english_ago(unit, count)
            };
        }
    }
    if french { "maintenant" } else { "now" }.to_owned()
}

fn french_ago(unit: Unit, count: i64) -> String {
    let special = match (unit, count) {
        (Unit::Year, 1) => Some("l’année dernière"),
        (Unit::Month, 1) => Some("le mois dernier"),
        (Unit::Week, 1) => Some("la semaine dernière"),
        (Unit::Day, 1) => Some("hier"),
        (Unit::Day, 2) => Some("avant-hier"),
        _ => None,
    };
    if let Some(text) = special {
        return text.to_owned();
    }
    let plural = count > 1;
    let word = match (unit, plural) {
        (Unit::Year, true) => "ans",
        (Unit::Year, false) => "an",
        (Unit::Month, _) => "mois",
        (Unit::Week, true) => "semaines",
        (Unit::Week, false) => "semaine",
        (Unit::Day, true) => "jours",
        (Unit::Day, false) => "jour",
        (Unit::Hour, true) => "heures",
        (Unit::Hour, false) => "heure",
        (Unit::Minute, true) => "minutes",
        (Unit::Minute, false) => "minute",
    };
    format!("il y a {} {word}", grouped(count, '\u{202f}'))
}

fn english_ago(unit: Unit, count: i64) -> String {
    let special = match (unit, count) {
        (Unit::Year, 1) => Some("last year"),
        (Unit::Month, 1) => Some("last month"),
        (Unit::Week, 1) => Some("last week"),
        (Unit::Day, 1) => Some("yesterday"),
        _ => None,
    };
    if let Some(text) = special {
        return text.to_owned();
    }
    let word = match unit {
        Unit::Year => "year",
        Unit::Month => "month",
        Unit::Week => "week",
        Unit::Day => "day",
        Unit::Hour => "hour",
        Unit::Minute => "minute",
    };
    let plural = if count == 1 { "" } else { "s" };
    format!("{} {word}{plural} ago", grouped(count, ','))
}

/// Les milliers séparés comme `Intl.NumberFormat` (espace fine en français).
fn grouped(count: i64, separator: char) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(separator);
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::relative_time;

    const MIN: i64 = 60_000;
    const HOUR: i64 = 60 * MIN;
    const DAY: i64 = 24 * HOUR;

    #[test]
    fn says_it_like_intl_relative_time_format() {
        let now = 1_800_000_000_000;
        let cases: [(i64, &str, &str); 12] = [
            (10_000, "maintenant", "now"),
            (-5 * MIN, "maintenant", "now"),
            (MIN, "il y a 1 minute", "1 minute ago"),
            (3 * HOUR, "il y a 3 heures", "3 hours ago"),
            (DAY, "hier", "yesterday"),
            (2 * DAY, "avant-hier", "2 days ago"),
            (5 * DAY, "il y a 5 jours", "5 days ago"),
            (8 * DAY, "la semaine dernière", "last week"),
            (25 * DAY, "il y a 4 semaines", "4 weeks ago"),
            (40 * DAY, "le mois dernier", "last month"),
            (400 * DAY, "l’année dernière", "last year"),
            (3 * 365 * DAY, "il y a 3 ans", "3 years ago"),
        ];
        for (ago, fr, en) in cases {
            assert_eq!(relative_time(now - ago, now, "fr"), fr, "{ago}");
            assert_eq!(relative_time(now - ago, now, "en-US"), en, "{ago}");
        }
    }
}
