//! La Famille — le CONTRÔLE PARENTAL d'un invité ou d'un membre mineur
//! (serveur 1.30.0, `family.parentalControls`). Pendant de `familyParental.ts`.
//!
//! Jamais plus large que le créateur : le profil reçoit l'INTERSECTION des
//! restrictions de son plafond et du contrôle voulu, écrite dans SA politique
//! Jellyfin — c'est Jellyfin qui l'applique.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::text::js_trim;

/// Une plage d'accès de Jellyfin (`AccessSchedule`) : heures locales, en
/// nombres à virgule (20,5 = 20 h 30).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccessScheduleDto {
    pub day_of_week: String,
    pub start_hour: f64,
    pub end_hour: f64,
}

/// Ce que la famille règle pour UN profil — les mots et les formes de `UserRights`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GuestParentalControls {
    /// Le score maximal de la table de Jellyfin ; rien : aucune limite.
    #[ts(type = "number | null")]
    pub max_parental_rating: Option<i64>,
    #[ts(type = "number | null")]
    pub max_parental_sub_rating: Option<i64>,
    /// Les types de titres SANS classification bloqués.
    pub block_unrated_items: Vec<String>,
    pub blocked_tags: Vec<String>,
    /// Vide : à toute heure (dans celles du créateur).
    pub access_schedules: Vec<AccessScheduleDto>,
}

/// Le PLAFOND : les restrictions du créateur, lues dans sa politique Jellyfin.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GuestParentalCeiling {
    #[ts(type = "number | null")]
    pub max_parental_rating: Option<i64>,
    #[ts(type = "number | null")]
    pub max_parental_sub_rating: Option<i64>,
    pub block_unrated_items: Vec<String>,
    pub blocked_tags: Vec<String>,
    pub access_schedules: Vec<AccessScheduleDto>,
    pub allowed_tags: Vec<String>,
}

/// Aucun contrôle : le profil suit son plafond, rien de plus.
pub fn guest_parental_none() -> GuestParentalControls {
    GuestParentalControls {
        max_parental_rating: None,
        max_parental_sub_rating: None,
        block_unrated_items: Vec::new(),
        blocked_tags: Vec::new(),
        access_schedules: Vec::new(),
    }
}

const WEEK: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// Plages qui ne s'ouvrent JAMAIS : Jellyfin permet l'accès quand
/// `début ≤ h ≤ fin`, et h < 24 toujours. Une liste VIDE voudrait dire « à
/// toute heure ».
pub fn guest_schedule_never() -> Vec<AccessScheduleDto> {
    vec![AccessScheduleDto {
        day_of_week: "Sunday".to_owned(),
        start_hour: 24.0,
        end_hour: 24.0,
    }]
}

/// Ce jour de la semaine est-il couvert par cette entrée ?
fn covers(entry_day: &str, day: &str) -> bool {
    match entry_day {
        "Everyday" => true,
        "Weekday" => WEEK[1..6].contains(&day),
        "Weekend" => day == WEEK[0] || day == WEEK[6],
        other => other == day,
    }
}

/// L'intersection de deux jeux de plages (vide = à toute heure). Jour par jour, triée.
pub fn intersect_schedules(a: &[AccessScheduleDto], b: &[AccessScheduleDto]) -> Vec<AccessScheduleDto> {
    if a.is_empty() {
        return b.to_vec();
    }
    if b.is_empty() {
        return a.to_vec();
    }
    let mut out: Vec<AccessScheduleDto> = Vec::new();
    for day in WEEK {
        for left in a.iter().filter(|entry| covers(&entry.day_of_week, day)) {
            for right in b.iter().filter(|entry| covers(&entry.day_of_week, day)) {
                let start_hour = left.start_hour.max(right.start_hour);
                let end_hour = left.end_hour.min(right.end_hour);
                let known = out
                    .iter()
                    .any(|x| x.day_of_week == day && x.start_hour == start_hour && x.end_hour == end_hour);
                if start_hour < end_hour && !known {
                    out.push(AccessScheduleDto {
                        day_of_week: day.to_owned(),
                        start_hour,
                        end_hour,
                    });
                }
            }
        }
    }
    if out.is_empty() { guest_schedule_never() } else { out }
}

type Limit = (Option<i64>, Option<i64>);

/// La note la plus basse ; à score égal, la sous-note la plus basse (absente = sans limite).
fn stricter_limit(a: Limit, b: Limit) -> Limit {
    let (Some(a_rating), Some(b_rating)) = (a.0, b.0) else {
        return if a.0.is_none() { b } else { a };
    };
    if a_rating != b_rating {
        return if a_rating < b_rating { a } else { b };
    }
    match (a.1, b.1) {
        (None, _) => b,
        (_, None) => a,
        (Some(a_sub), Some(b_sub)) => {
            if a_sub <= b_sub {
                a
            } else {
                b
            }
        }
    }
}

/// La réunion de deux listes, sans doublon (casse et blancs de bord indifférents),
/// dans l'ordre d'arrivée.
fn union(a: &[String], b: &[String]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for value in a.iter().chain(b) {
        let key = js_trim(value).to_lowercase();
        if !seen.contains(&key) {
            seen.push(key);
            out.push(value.clone());
        }
    }
    out
}

/// Ce que le profil reçoit : le plafond ET le contrôle voulu — la note la plus
/// basse, les types non classés et étiquettes bloquées réunis, les étiquettes
/// PERMISES du créateur imposées, les plages recoupées (jamais plus larges).
pub fn effective_guest_parental(
    ceiling: &GuestParentalCeiling,
    wanted: &GuestParentalControls,
) -> GuestParentalCeiling {
    let limit = stricter_limit(
        (ceiling.max_parental_rating, ceiling.max_parental_sub_rating),
        (wanted.max_parental_rating, wanted.max_parental_sub_rating),
    );
    GuestParentalCeiling {
        max_parental_rating: limit.0,
        max_parental_sub_rating: limit.0.and(limit.1),
        block_unrated_items: union(&ceiling.block_unrated_items, &wanted.block_unrated_items),
        blocked_tags: union(&ceiling.blocked_tags, &wanted.blocked_tags),
        allowed_tags: ceiling.allowed_tags.clone(),
        access_schedules: intersect_schedules(&ceiling.access_schedules, &wanted.access_schedules),
    }
}
