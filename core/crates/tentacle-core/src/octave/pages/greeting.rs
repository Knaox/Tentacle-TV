//! Le MOT D'ACCUEIL d'Octave — `shared/octave/pages/greeting.ts`. Règle PURE :
//! l'heure, le jour, le prénom et ce qu'on écoute donnent une PHRASE parmi
//! plusieurs (clés i18n `octaveHome.greet.*`), choisie de façon stable — la
//! même tout au long d'un moment de la journée, une autre au moment suivant ou
//! le lendemain. Jamais deux phrases à deux rendus voisins ; jamais de réseau.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// L'heure LOCALE de l'appareil, telle que son horloge la lit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i64,
    /// 1 à 12.
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    /// 0 = dimanche.
    pub weekday: u32,
}

impl LocalTime {
    /// D'après l'heure UTC (ms) et le décalage de l'heure locale sur UTC (minutes ; Paris l'été : 120).
    pub fn from_utc(now_ms: f64, offset_minutes: i32) -> Self {
        let local_seconds = (now_ms / 1000.0).floor() as i64 + i64::from(offset_minutes) * 60;
        let days = local_seconds.div_euclid(86_400);
        let hour = (local_seconds.rem_euclid(86_400) / 3600) as u32;
        // Le 1er janvier 1970 était un jeudi.
        let weekday = (days + 4).rem_euclid(7) as u32;
        // Jours → date civile (algorithme de Hinnant).
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let day_of_era = z.rem_euclid(146_097);
        let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = (day_of_year - (153 * shifted_month + 2) / 5 + 1) as u32;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        } as u32;
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self {
            year,
            month,
            day,
            hour,
            weekday,
        }
    }

    fn day_stamp(&self) -> String {
        format!("{}-{}-{}", self.year, self.month, self.day)
    }
}

pub fn greeting_moment(hour: u32) -> &'static str {
    match hour {
        0..=4 => "lateNight",
        5..=11 => "morning",
        12..=13 => "midday",
        14..=17 => "afternoon",
        18..=21 => "evening",
        _ => "night",
    }
}

fn moment_lines(moment: &str) -> &'static [&'static str] {
    match moment {
        "lateNight" => &["lateNightAwake", "lateNightBest"],
        "morning" => &["morningStart", "morningCoffee", "morningBright"],
        "midday" => &["middayBreak", "middayLunch"],
        "afternoon" => &["afternoonNice", "afternoonCarry", "afternoonSound"],
        "evening" => &["eveningStarts", "eveningTempo", "eveningNice"],
        _ => &["nightLast", "nightYours"],
    }
}

/// La phrase du jour, quand le jour a quelque chose à dire (0 = dimanche).
fn day_line(weekday: u32, moment: &str) -> Option<&'static str> {
    let weekend = weekday == 0 || weekday == 6;
    if weekday == 1 && moment == "morning" {
        Some("mondayMorning")
    } else if weekday == 5 && (moment == "evening" || moment == "night") {
        Some("fridayEvening")
    } else if weekend && moment == "morning" {
        Some("weekendMorning")
    } else if weekday == 0 && (moment == "afternoon" || moment == "evening") {
        Some("sundaySlow")
    } else {
        None
    }
}

/// Petit hachage stable (FNV-1a sur les unités UTF-16, comme le TypeScript).
fn hash(text: &str) -> u32 {
    text.encode_utf16().fold(0x811c_9dc5_u32, |hash, unit| {
        (hash ^ u32::from(unit)).wrapping_mul(0x0100_0193)
    })
}

/// La phrase à dire : sa clé (espace `music`) et ses variables.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveGreeting")]
pub struct Greeting {
    /// Ce qui fixe la phrase : le compte, le jour, le moment. Tant que ce créneau ne change pas, la phrase
    /// déjà dite est REDITE (un remontage de l'accueil ne la change pas, même si l'artiste est arrivé).
    pub slot: String,
    pub key: String,
    pub name: Option<String>,
    pub artist: Option<String>,
}

pub fn pick_greeting(now: LocalTime, name: Option<&str>, artist: Option<&str>, seed: &str) -> Greeting {
    let moment = greeting_moment(now.hour);
    let mut pool: Vec<&str> = moment_lines(moment).to_vec();
    // Le jour compte double : un vendredi soir se dit plus souvent qu'un soir quelconque.
    if let Some(line) = day_line(now.weekday, moment) {
        pool.extend([line, line]);
    }
    // La nuit profonde ne parle pas de l'artiste : on ne relance pas quelqu'un qui veut dormir.
    if artist.is_some() && moment != "lateNight" {
        pool.extend(["artistBack", "artistWaiting"]);
    }
    let id = pool[hash(&format!("{}|{moment}|{seed}", now.day_stamp())) as usize % pool.len()];
    Greeting {
        slot: format!("{seed}|{}|{moment}", now.day_stamp()),
        key: format!("octaveHome.greet.{id}{}", if name.is_some() { "_name" } else { "" }),
        name: name.map(str::to_owned),
        artist: artist.filter(|_| id.starts_with("artist")).map(str::to_owned),
    }
}

/// Le prénom à dire : le premier mot du nom du compte, s'il ressemble à un prénom (des lettres, 2 à 20) —
/// « oa1 », « admin_2 » ou une adresse ne se disent pas.
pub fn greeting_name(account_name: Option<&str>) -> Option<String> {
    let first = account_name?
        .trim()
        .split(|c: char| c.is_whitespace() || matches!(c, '.' | '_' | '@' | '-'))
        .next()
        .unwrap_or_default();
    let length = first.encode_utf16().count();
    if !(2..=20).contains(&length) || !first.chars().all(char::is_alphabetic) {
        return None;
    }
    const NOT_A_NAME: [&str; 8] = [
        "admin",
        "administrator",
        "administrateur",
        "root",
        "user",
        "guest",
        "test",
        "demo",
    ];
    if NOT_A_NAME.contains(&first.to_lowercase().as_str()) {
        return None;
    }
    let mut letters = first.chars();
    let head: String = letters.next()?.to_uppercase().collect();
    Some(format!("{head}{}", letters.as_str()))
}

#[cfg(test)]
mod tests {
    use super::{LocalTime, greeting_moment, greeting_name, pick_greeting};

    /// 26 octobre 2026 = un lundi.
    fn at(day: u32, hour: u32) -> LocalTime {
        let date = 26 + day;
        let (month, day_of_month) = if date > 31 { (11, date - 31) } else { (10, date) };
        LocalTime {
            year: 2026,
            month,
            day: day_of_month,
            hour,
            weekday: (1 + day) % 7,
        }
    }

    #[test]
    fn the_day_is_cut_in_moments() {
        let moments: Vec<_> = [2, 7, 12, 15, 19, 23].into_iter().map(greeting_moment).collect();
        assert_eq!(
            moments,
            ["lateNight", "morning", "midday", "afternoon", "evening", "night"]
        );
    }

    #[test]
    fn the_local_time_is_read_from_utc_and_the_offset() {
        // 26/10/2026 08:30 UTC, à Paris l'hiver (+60) : lundi 9 h.
        let now = LocalTime::from_utc(1_793_003_400_000.0, 60);
        assert_eq!(
            (now.year, now.month, now.day, now.hour, now.weekday),
            (2026, 10, 26, 9, 1)
        );
        // À minuit moins le quart UTC, +120 : le lendemain.
        let late = LocalTime::from_utc(1_793_058_300_000.0, 120);
        assert_eq!((late.day, late.hour, late.weekday), (27, 1, 2));
        // Avant 1970, à l'ouest : la veille.
        let old = LocalTime::from_utc(0.0, -300);
        assert_eq!(
            (old.year, old.month, old.day, old.hour, old.weekday),
            (1969, 12, 31, 19, 3)
        );
    }

    #[test]
    fn it_is_stable_within_a_moment_and_varies_from_day_to_day() {
        let first = pick_greeting(LocalTime { hour: 14, ..at(1, 0) }, None, None, "");
        let later = pick_greeting(LocalTime { hour: 17, ..at(1, 0) }, None, None, "");
        assert_eq!(first, later);
        let keys: std::collections::HashSet<_> = (0..14)
            .map(|day| pick_greeting(at(day, 19), None, None, "").key)
            .collect();
        assert!(keys.len() > 1);
    }

    #[test]
    fn the_same_sentence_as_typescript() {
        // Relevé du TypeScript (`pickGreeting`, mêmes entrées) : le hachage et l'ordre du bassin sont les siens.
        let monday = pick_greeting(at(0, 9), None, None, "");
        assert_eq!(monday.key, "octaveHome.greet.morningBright");
        let named = pick_greeting(at(1, 9), Some("Damien"), None, "");
        assert!(named.key.ends_with("_name"));
        assert_eq!(named.slot, "|2026-10-27|morning");
        assert_eq!(named.name.as_deref(), Some("Damien"));
    }

    #[test]
    fn the_artist_is_named_only_when_known_and_never_in_the_dead_of_night() {
        let with_artist: Vec<_> = (0..30)
            .map(|day| pick_greeting(at(day, 15), None, Some("Daft Punk"), ""))
            .collect();
        assert!(
            with_artist
                .iter()
                .any(|greeting| greeting.artist.as_deref() == Some("Daft Punk"))
        );
        assert!((0..30).all(|day| {
            !pick_greeting(at(day, 3), None, Some("Daft Punk"), "")
                .key
                .contains("artist")
        }));
        assert!((0..30).all(|day| !pick_greeting(at(day, 15), None, None, "").key.contains("artist")));
    }

    #[test]
    fn friday_evening_and_the_weekend_are_known() {
        let friday: Vec<_> = (0..20)
            .map(|i| pick_greeting(at(4, 19), None, None, &format!("u{i}")).key)
            .collect();
        assert!(friday.contains(&"octaveHome.greet.fridayEvening".to_owned()));
        let saturday: Vec<_> = (0..20)
            .map(|i| pick_greeting(at(5, 9), None, None, &format!("u{i}")).key)
            .collect();
        assert!(saturday.contains(&"octaveHome.greet.weekendMorning".to_owned()));
    }

    #[test]
    fn a_first_name_is_kept_an_identifier_is_not() {
        assert_eq!(greeting_name(Some("damien")).as_deref(), Some("Damien"));
        assert_eq!(greeting_name(Some("Léa Martin")).as_deref(), Some("Léa"));
        assert_eq!(greeting_name(Some("jean.dupont")).as_deref(), Some("Jean"));
        for refused in ["oa1", "admin", "x", "", "Knaoxtest2"] {
            assert_eq!(greeting_name(Some(refused)), None, "{refused}");
        }
        assert_eq!(greeting_name(None), None);
    }
}
