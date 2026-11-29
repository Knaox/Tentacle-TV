//! Ce qu'un correctif DÉJÀ LU doit encore passer — pendant de la seconde
//! moitié de `userRightsPatch.ts` : ce qui doit exister dans Jellyfin, et ce
//! qu'un administrateur ne se fait pas à lui-même.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::contract::{USER_RIGHTS_FIELDS, UserRightsKind};
use super::patch::{normalize_jellyfin_id, strings};
use crate::accounts::access::schedule_covers_weekday;
use crate::family::parental::AccessScheduleDto;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRightsLibrary {
    pub id: String,
    pub name: String,
    pub collection_type: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRightsRating {
    pub name: String,
    pub score: f64,
    pub sub_score: Option<f64>,
}

/// `GET /api/admin/users/rights/options` — ce que Jellyfin propose, pour régler.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRightsOptions {
    pub libraries: Vec<UserRightsLibrary>,
    /// La table de Jellyfin (`/Localization/ParentalRatings`).
    pub parental_ratings: Vec<UserRightsRating>,
    #[serde(default)]
    pub unrated_item_types: Vec<String>,
    /// Les étiquettes déjà posées sur des titres de la bibliothèque.
    #[serde(default)]
    pub known_tags: Vec<String>,
}

/// Ce qui doit EXISTER dans Jellyfin : bibliothèques nommées, note de sa
/// table. Rend les clés refusées (vide : tout existe). `patch` : un correctif
/// déjà lu par `parse_user_rights_patch`.
pub fn patch_against_options(patch: &Map<String, Value>, options: &UserRightsOptions) -> Vec<&'static str> {
    let libraries: Vec<String> = options
        .libraries
        .iter()
        .map(|library| normalize_jellyfin_id(&library.id))
        .collect();
    let exists = |value: &Value| {
        strings(value, None).is_some_and(|ids| ids.iter().all(|id| libraries.contains(&normalize_jellyfin_id(id))))
    };
    let folder_lists = USER_RIGHTS_FIELDS
        .iter()
        .filter(|spec| spec.kind == UserRightsKind::FolderList);
    let mut fields: Vec<&'static str> = folder_lists
        .filter(|spec| patch.get(spec.key).is_some_and(|value| !exists(value)))
        .map(|spec| spec.key)
        .collect();
    let number = |key: &str| patch.get(key).and_then(Value::as_f64);
    if let Some(rating) = number("maxParentalRating")
        && !options.parental_ratings.iter().any(|entry| entry.score == rating)
    {
        fields.push("maxParentalRating");
    }
    // Une sous-note n'a de sens que si la table en porte ; sinon, refusée.
    if let Some(sub_rating) = number("maxParentalSubRating")
        && !options
            .parental_ratings
            .iter()
            .any(|entry| entry.sub_score == Some(sub_rating))
    {
        fields.push("maxParentalSubRating");
    }
    fields
}

/// L'heure LOCALE de qui évalue : le jour de la semaine (0 = dimanche), et
/// l'heure à la MINUTE (`getHours() + getMinutes() / 60` : les secondes ne
/// comptent pas).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalMoment {
    pub weekday: usize,
    pub hour: f64,
}

impl LocalMoment {
    /// D'après l'instant `now` (ms) et le décalage du fuseau à cet instant (minutes à AJOUTER à l'UTC).
    pub fn at(now: f64, offset_minutes: f64) -> Self {
        const MINUTE: f64 = 60_000.0;
        const DAY_MINUTES: f64 = 1_440.0;
        let minutes = (now / MINUTE + offset_minutes).floor();
        let day = (minutes / DAY_MINUTES).floor();
        let of_day = minutes - day * DAY_MINUTES;
        // Le 1er janvier 1970 était un jeudi (4).
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let weekday = (day + 4.0).rem_euclid(7.0) as usize;
        Self {
            weekday,
            hour: (of_day / 60.0).floor() + (of_day % 60.0) / 60.0,
        }
    }
}

/// Des plages horaires permettent-elles ce moment ? La règle de Jellyfin
/// 10.11.11 (`IsParentalScheduleAllowed`) : aucune plage = permis ; sinon un
/// jour couvert dont `startHour ≤ h ≤ endHour`, bornes incluses.
pub fn schedules_allow_at(schedules: &[AccessScheduleDto], moment: LocalMoment) -> bool {
    schedules.is_empty()
        || schedules.iter().any(|entry| {
            schedule_covers_weekday(&entry.day_of_week, moment.weekday)
                && moment.hour >= entry.start_hour
                && moment.hour <= entry.end_hour
        })
}

/// Ce qu'un administrateur ne se fait pas à LUI-MÊME (`self_lockout`) : se
/// retirer l'administration, se désactiver, ou se poser un programme d'accès
/// qui l'exclut à l'instant. Rend les clés en cause (vide : rien à refuser).
pub fn self_lockout_keys(patch: &Map<String, Value>, moment: LocalMoment) -> Vec<&'static str> {
    let mut keys = Vec::new();
    if patch.get("isAdministrator") == Some(&Value::Bool(false)) {
        keys.push("isAdministrator");
    }
    if patch.get("isDisabled") == Some(&Value::Bool(true)) {
        keys.push("isDisabled");
    }
    let schedules = patch
        .get("accessSchedules")
        .cloned()
        .map(serde_json::from_value::<Vec<AccessScheduleDto>>);
    if let Some(Ok(schedules)) = schedules
        && !schedules_allow_at(&schedules, moment)
    {
        keys.push("accessSchedules");
    }
    keys
}
