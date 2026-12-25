//! Le contrôle parental À L'ÉCRAN — pendant de `components/parental/parentalModel.ts` et
//! `guestParental.ts` (web) : l'échelle des notes de Jellyfin regroupée par niveau, les types non
//! classés, les étiquettes, les plages horaires, et le résumé de ce qui sera EN VIGUEUR. Tout se
//! montre comme l'onglet « Contrôle parental » du tableau de bord de Jellyfin 10.11.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::parental::{
    AccessScheduleDto, GuestParentalCeiling, GuestParentalControls, effective_guest_parental, guest_schedule_never,
};
use super::parental_age::ParentalRating;

/// Un niveau de l'échelle : plusieurs pays y posent leur nom (« 12 », « PG-13 »…).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ParentalRatingChoice")]
pub struct RatingChoice {
    pub key: String,
    pub score: i64,
    #[ts(type = "number | null")]
    pub sub_score: Option<i64>,
    pub names: Vec<String>,
}

pub fn rating_key(score: i64, sub_score: Option<i64>) -> String {
    match sub_score {
        Some(sub) => format!("{score}.{sub}"),
        None => score.to_string(),
    }
}

/// La table regroupée par (score, sous-score), du plus permissif au moins, sans doublon de nom.
pub fn rating_choices(options: &[ParentalRating]) -> Vec<RatingChoice> {
    let mut choices: Vec<RatingChoice> = Vec::new();
    for option in options {
        let key = rating_key(option.score, option.sub_score);
        let at = match choices.iter().position(|choice| choice.key == key) {
            Some(at) => at,
            None => {
                choices.push(RatingChoice {
                    key,
                    score: option.score,
                    sub_score: option.sub_score,
                    names: Vec::new(),
                });
                choices.len() - 1
            }
        };
        if !choices[at].names.contains(&option.name) {
            choices[at].names.push(option.name.clone());
        }
    }
    choices.sort_by_key(|choice| (choice.score, choice.sub_score.unwrap_or(-1)));
    choices
}

/// Le niveau de la note posée ; une note que la table ne connaît plus reste montrée (sans nom).
pub fn current_rating(choices: &[RatingChoice], score: Option<i64>, sub_score: Option<i64>) -> Option<RatingChoice> {
    let score = score?;
    let key = rating_key(score, sub_score);
    Some(
        choices
            .iter()
            .find(|choice| choice.key == key)
            .cloned()
            .unwrap_or(RatingChoice {
                key,
                score,
                sub_score,
                names: Vec::new(),
            }),
    )
}

/// Les noms réunis par « / » ; `max` raccourcit pour un résumé (« TV-14-D/TV-14-L +13 »).
pub fn rating_label(choice: &RatingChoice, max: Option<usize>) -> String {
    match max {
        Some(max) if choice.names.len() > max => {
            format!("{} +{}", choice.names[..max].join("/"), choice.names.len() - max)
        }
        _ => choice.names.join("/"),
    }
}

/// Les types non classés que Jellyfin propose de bloquer, dans SON ordre.
pub const JELLYFIN_UNRATED_TYPES: [&str; 7] = [
    "Book",
    "ChannelContent",
    "LiveTvChannel",
    "Movie",
    "Music",
    "Trailer",
    "Series",
];

/// Les cases à montrer : celles de Jellyfin que le serveur propose, puis tout type posé autrement.
pub fn unrated_types_shown(offered: &[String], value: &[String]) -> Vec<String> {
    let mut shown: Vec<String> = JELLYFIN_UNRATED_TYPES
        .iter()
        .filter(|kind| offered.iter().any(|offer| offer == *kind))
        .map(|kind| (*kind).to_owned())
        .collect();
    for kind in value {
        if !shown.contains(kind) {
            shown.push(kind.clone());
        }
    }
    shown
}

/// Une étiquette telle que Jellyfin la compare : espaces resserrés, casse gardée.
pub fn normalize_tag(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Ajoute une étiquette, sans doublon (casse ignorée).
pub fn add_tag(list: &[String], raw: &str) -> Vec<String> {
    let tag = normalize_tag(raw);
    let mut out = list.to_vec();
    if !tag.is_empty()
        && !list
            .iter()
            .any(|existing| existing.to_lowercase() == tag.to_lowercase())
    {
        out.push(tag);
    }
    out
}

pub fn remove_tag(list: &[String], tag: &str) -> Vec<String> {
    list.iter().filter(|existing| *existing != tag).cloned().collect()
}

/// Les suggestions : connues, absentes de la liste, qui contiennent la saisie (`max` au plus).
pub fn tag_suggestions(known: &[String], list: &[String], query: &str, max: usize) -> Vec<String> {
    let query = normalize_tag(query).to_lowercase();
    known
        .iter()
        .filter(|tag| {
            let lower = tag.to_lowercase();
            !list.iter().any(|taken| taken.to_lowercase() == lower) && (query.is_empty() || lower.contains(&query))
        })
        .take(max)
        .cloned()
        .collect()
}

/// Ajoute ou retire un identifiant, sans doublon, en gardant l'ordre.
pub fn toggle_in_list(list: &[String], id: &str, on: bool) -> Vec<String> {
    let mut out: Vec<String> = list.iter().filter(|existing| *existing != id).cloned().collect();
    if on {
        out.push(id.to_owned());
    }
    out
}

/// Les jours, dans l'ordre de Jellyfin.
pub const SCHEDULE_DAYS: [&str; 10] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Everyday",
    "Weekday",
    "Weekend",
];

/// Les heures proposées, à la demi-heure : 0, 0,5 … 24.
pub fn schedule_hours() -> Vec<f64> {
    (0..=48).map(|half| f64::from(half) / 2.0).collect()
}

/// Une heure comme Jellyfin l'écrit : 7,5 → « 7:30 », 24 (minuit, la fin du jour) → « 0:00 ».
pub fn format_hour(hour: f64) -> String {
    let whole = hour.floor();
    let minutes = ((hour - whole) * 60.0).round() as i64;
    format!("{}:{minutes:02}", (whole as i64) % 24)
}

pub fn schedule_is_valid(schedule: &AccessScheduleDto) -> bool {
    schedule.start_hour >= 0.0 && schedule.end_hour <= 24.0 && schedule.start_hour < schedule.end_hour
}

pub fn same_schedule(a: &AccessScheduleDto, b: &AccessScheduleDto) -> bool {
    a.day_of_week == b.day_of_week && a.start_hour == b.start_hour && a.end_hour == b.end_hour
}

/// « Jamais » : la plage sentinelle que le serveur pose quand les plages ne se recoupent pas.
pub fn is_never_schedule(list: &[AccessScheduleDto]) -> bool {
    let never = guest_schedule_never();
    !list.is_empty()
        && list
            .iter()
            .all(|schedule| never.iter().any(|n| same_schedule(schedule, n)))
}

/// Ajoute une plage valide et nouvelle (elle remplace « Jamais ») ; sinon la liste inchangée.
pub fn add_schedule(list: &[AccessScheduleDto], schedule: AccessScheduleDto) -> Vec<AccessScheduleDto> {
    let base: &[AccessScheduleDto] = if is_never_schedule(list) { &[] } else { list };
    if !schedule_is_valid(&schedule) || base.iter().any(|existing| same_schedule(existing, &schedule)) {
        return list.to_vec();
    }
    let mut out = base.to_vec();
    out.push(schedule);
    out
}

pub fn remove_schedule(list: &[AccessScheduleDto], index: usize) -> Vec<AccessScheduleDto> {
    list.iter()
        .enumerate()
        .filter(|(at, _)| *at != index)
        .map(|(_, schedule)| schedule.clone())
        .collect()
}

/// Vrai dès que quelque chose est posé : note, type non classé, étiquette ou plage.
pub fn has_guest_parental(controls: &GuestParentalControls) -> bool {
    controls.max_parental_rating.is_some()
        || !controls.block_unrated_items.is_empty()
        || !controls.blocked_tags.is_empty()
        || !controls.access_schedules.is_empty()
}

/// Un fragment du résumé : une clé de l'espace `userRights` et ses valeurs.
#[derive(Clone, Debug, PartialEq)]
pub struct ParentalSummaryPart {
    pub key: &'static str,
    pub values: Vec<(&'static str, String)>,
}

fn part(key: &'static str, values: Vec<(&'static str, String)>) -> ParentalSummaryPart {
    ParentalSummaryPart { key, values }
}

/// Ce qui sera EN VIGUEUR — la règle du serveur rejouée sur le brouillon ; les niveaux nomment
/// la note (deux noms au plus), sinon son score.
pub fn effective_parental_summary(
    ceiling: &GuestParentalCeiling,
    wanted: &GuestParentalControls,
    choices: &[RatingChoice],
) -> Vec<ParentalSummaryPart> {
    let effective = effective_guest_parental(ceiling, wanted);
    let mut parts = Vec::new();
    if let Some(score) = effective.max_parental_rating {
        let named = current_rating(choices, Some(score), effective.max_parental_sub_rating)
            .filter(|choice| !choice.names.is_empty())
            .map(|choice| rating_label(&choice, Some(2)));
        parts.push(match named {
            Some(rating) => part("summary.ratingMax", vec![("rating", rating)]),
            None => part("summary.ratingMaxScore", vec![("score", score.to_string())]),
        });
    }
    let counted = [
        ("summary.unrated", effective.block_unrated_items.len()),
        ("summary.blockedTags", effective.blocked_tags.len()),
        ("summary.allowedTags", effective.allowed_tags.len()),
    ];
    for (key, count) in counted {
        if count > 0 {
            parts.push(part(key, vec![("count", count.to_string())]));
        }
    }
    if is_never_schedule(&effective.access_schedules) {
        parts.push(part("summary.scheduleNever", Vec::new()));
    } else if !effective.access_schedules.is_empty() {
        parts.push(part(
            "summary.schedules",
            vec![("count", effective.access_schedules.len().to_string())],
        ));
    }
    if parts.is_empty() {
        parts.push(part("summary.noParental", Vec::new()));
    }
    parts
}
