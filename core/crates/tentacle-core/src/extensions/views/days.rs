//! LES JOURS d'un calendrier : le mois en semaines, un jour en mots. Tout est PUR — l'extension dit les dates (le jour
//! LOCAL de chaque sortie, aujourd'hui) ; ici on ne calcule que la grille d'un mois, sur des dates civiles. `lang` : le
//! code de langue de l'app (« fr », sinon l'anglais).

use super::model_nodes::ViewCalendarEvent;
use crate::text::when::{WhenStyle, format_day_text};

/// Le nombre de jours depuis le 1er janvier 1970 (algorithme de Howard Hinnant).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        yoe + era * 400 + i64::from(month <= 2),
        month,
        doy - (153 * mp + 2) / 5 + 1,
    )
}

/// « AAAA-MM-JJ » ou « AAAA-MM » → année, mois, jour (le 1er par défaut) ; rien si ce n'est pas une date.
pub fn parse(text: &str) -> Option<(i64, i64, i64)> {
    let mut parts = text.split('-');
    let year: i64 = parts.next().filter(|part| part.len() == 4)?.parse().ok()?;
    let month: i64 = parts.next().filter(|part| part.len() == 2)?.parse().ok()?;
    let day: i64 = match parts.next() {
        Some(day) => day.get(..2)?.parse().ok()?,
        None => 1,
    };
    let valid = (1..=12).contains(&month) && civil_from_days(days_from_civil(year, month, day)) == (year, month, day);
    valid.then_some((year, month, day))
}

fn write((year, month, day): (i64, i64, i64)) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

/// Le jour de la semaine, 0 = lundi.
pub fn weekday(date: &str) -> Option<usize> {
    let (year, month, day) = parse(date)?;
    usize::try_from((days_from_civil(year, month, day) + 3).rem_euclid(7)).ok()
}

/// Un jour d'un mois montré en grille.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonthDay {
    pub date: String,
    pub number: i64,
    /// Du mois montré (un jour des mois voisins complète les semaines).
    pub inside: bool,
}

/// Les semaines entières (du lundi au dimanche) du mois où tombe `period`.
pub fn month_weeks(period: &str) -> Option<Vec<Vec<MonthDay>>> {
    let (year, month, _) = parse(period)?;
    let first = days_from_civil(year, month, 1);
    let next = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let last = days_from_civil(next.0, next.1, 1) - 1;
    let start = first - (first + 3).rem_euclid(7);
    let end = last + 6 - (last + 3).rem_euclid(7);
    let days: Vec<MonthDay> = (start..=end)
        .map(|day| {
            let civil = civil_from_days(day);
            MonthDay {
                date: write(civil),
                number: civil.2,
                inside: (first..=last).contains(&day),
            }
        })
        .collect();
    Some(days.chunks(7).map(<[MonthDay]>::to_vec).collect())
}

/// Les sept jours de la semaine où tombe `period` ; sinon rien.
pub fn week_days(period: &str) -> Option<Vec<String>> {
    let (year, month, day) = parse(period)?;
    let at = days_from_civil(year, month, day);
    let start = at - (at + 3).rem_euclid(7);
    Some((start..start + 7).map(|day| write(civil_from_days(day))).collect())
}

/// Le nom d'un jour de la semaine, court.
pub fn weekday_short(index: usize, lang: &str) -> &'static str {
    const FR: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
    const EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let names = if lang == "fr" { FR } else { EN };
    names[index.min(6)]
}

/// Le nom d'un jour de la semaine, en entier, capitale en tête (un titre).
pub fn weekday_long(index: usize, lang: &str) -> &'static str {
    const FR: [&str; 7] = ["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche"];
    const EN: [&str; 7] = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    let names = if lang == "fr" { FR } else { EN };
    names[index.min(6)]
}

/// Les sorties groupées par jour, dans l'ordre où l'extension les sert.
pub fn group_days(events: &[ViewCalendarEvent]) -> Vec<(&str, Vec<&ViewCalendarEvent>)> {
    let mut days: Vec<(&str, Vec<&ViewCalendarEvent>)> = Vec::new();
    for event in events {
        match days.last_mut() {
            Some((date, list)) if *date == event.date => list.push(event),
            _ => days.push((event.date.as_str(), vec![event])),
        }
    }
    days
}

/// Les jours servis, avec AUJOURD'HUI à sa place s'il n'a rien : quand la période s'ouvre sur lui
/// (`value`), ou qu'il tombe entre son premier et son dernier jour. Une période sans aucune sortie le
/// reste (la vue dit alors son état vide). PUR, testé.
pub fn with_today<'a>(
    days: Vec<(&'a str, Vec<&'a ViewCalendarEvent>)>,
    today: Option<&'a str>,
    value: &str,
) -> Vec<(&'a str, Vec<&'a ViewCalendarEvent>)> {
    let Some(today) = today else {
        return days;
    };
    let (Some(first), Some(last)) = (days.first().map(|day| day.0), days.last().map(|day| day.0)) else {
        return days;
    };
    if days.iter().any(|(date, _)| *date == today) {
        return days;
    }
    let inside = value == today || (first < today && today < last);
    if !inside {
        return days;
    }
    let mut days = days;
    let at = days.iter().position(|(date, _)| *date > today).unwrap_or(days.len());
    days.insert(at, (today, Vec::new()));
    days
}

/// Le nom d'un jour « AAAA-MM-JJ » dans la langue de l'app (« ven. 20 nov. ») ; un texte qui
/// n'est pas une date est rendu tel quel.
pub fn day_label(date: &str, lang: &str) -> String {
    format_day_text(date, lang, WhenStyle::WeekdayDay).unwrap_or_else(|| date.to_owned())
}

#[cfg(test)]
mod tests {
    use super::super::model::ViewTone;
    use super::*;

    #[test]
    fn a_month_is_whole_weeks_from_monday() {
        let weeks = month_weeks("2026-12-24").expect("un mois");
        assert_eq!(weeks.len(), 5);
        assert_eq!(weeks[0][0].date, "2026-11-30");
        assert!(!weeks[0][0].inside && weeks[0][1].inside);
        assert_eq!((weeks[4][3].date.as_str(), weeks[4][3].number), ("2026-12-31", 31));
        assert_eq!(weeks[4][6].date, "2027-01-03");
        // Février 2021 tient en quatre semaines, un mois nommé sans jour se lit aussi.
        assert_eq!(month_weeks("2021-02").map(|weeks| weeks.len()), Some(4));
        assert!(month_weeks("2026-W46").is_none() && month_weeks("bientôt").is_none());
    }

    #[test]
    fn a_week_and_its_days_are_named() {
        let week = week_days("2026-12-24").expect("une semaine");
        assert_eq!((week[0].as_str(), week[6].as_str()), ("2026-12-21", "2026-12-27"));
        assert_eq!(weekday("2026-12-24"), Some(3));
        assert_eq!((weekday_short(3, "fr"), weekday_long(3, "en")), ("jeu.", "Thursday"));
        assert_eq!(
            week_days("2024-02-29").map(|week| week[0].clone()),
            Some("2024-02-26".into())
        );
        assert!(parse("2026-02-30").is_none());
    }

    #[test]
    fn a_day_is_named_in_the_language_of_the_app() {
        assert_eq!(day_label("2026-11-20", "fr"), "ven. 20 nov.");
        assert_eq!(day_label("2026-11-20", "en"), "Fri, Nov 20");
        assert_eq!(day_label("bientôt", "fr"), "bientôt");
        assert_eq!(day_label("2026-13-01", "fr"), "2026-13-01");
    }

    fn event(date: &str) -> ViewCalendarEvent {
        ViewCalendarEvent {
            id: date.into(),
            date: date.into(),
            time: None,
            title: "t".into(),
            subtitle: None,
            image: None,
            tone: ViewTone::Neutral,
            badges: Vec::new(),
            logos: Vec::new(),
            subject: None,
            open: None,
            backdrop: None,
        }
    }

    fn dates(days: &[(&str, Vec<&ViewCalendarEvent>)]) -> Vec<String> {
        days.iter()
            .map(|(date, list)| format!("{date}:{}", list.len()))
            .collect()
    }

    #[test]
    fn today_takes_its_place_even_empty() {
        let (a, c) = (event("2026-12-03"), event("2026-12-07"));
        let days = vec![("2026-12-03", vec![&a]), ("2026-12-07", vec![&c])];
        // Entre deux jours servis : il s'intercale, vide.
        let got = with_today(days.clone(), Some("2026-12-05"), "2026-12-01");
        assert_eq!(dates(&got), ["2026-12-03:1", "2026-12-05:0", "2026-12-07:1"]);
        // La période s'ouvre sur lui, avant tous les autres jours : en tête.
        let got = with_today(days.clone(), Some("2026-12-01"), "2026-12-01");
        assert_eq!(dates(&got), ["2026-12-01:0", "2026-12-03:1", "2026-12-07:1"]);
        // Après le dernier jour, la période ne s'ouvrant pas sur lui : hors période, rien.
        let got = with_today(days.clone(), Some("2026-12-09"), "2026-12-01");
        assert_eq!(dates(&got), ["2026-12-03:1", "2026-12-07:1"]);
        // Déjà servi : rien ne change ; sans `today` (une extension d'avant), rien non plus.
        let got = with_today(days.clone(), Some("2026-12-07"), "2026-12-07");
        assert_eq!(dates(&got), ["2026-12-03:1", "2026-12-07:1"]);
        assert_eq!(
            dates(&with_today(days, None, "2026-12-05")),
            ["2026-12-03:1", "2026-12-07:1"]
        );
        // Une période vide le reste.
        assert!(with_today(Vec::new(), Some("2026-12-05"), "2026-12-05").is_empty());
    }
}
