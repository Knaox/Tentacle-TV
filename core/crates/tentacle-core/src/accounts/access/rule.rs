//! La règle de l'ACCÈS d'un compte — PURE : l'horloge (`now`) et le fuseau
//! (`zone`) sont injectés. Pendant de `accountAccessRule.ts`.
//!
//! Les plages horaires sont celles de Jellyfin 10.11
//! (`IsParentalScheduleAllowed`) : aucune plage = permis ; sinon l'heure
//! LOCALE h d'un jour couvert vérifie `StartHour ≤ h ≤ EndHour`, bornes
//! INCLUSES. h < 24 toujours : la plage sentinelle `{ Sunday, 24, 24 }` ne
//! s'ouvre jamais.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::contract::AccountAccessState;
use crate::family::parental::AccessScheduleDto;

/// Le fuseau : les minutes à AJOUTER à l'heure UTC pour avoir l'heure locale,
/// à cet instant (ms). Le cœur n'a pas de fuseau à lui : l'hôte le donne.
pub type Zone<'a> = &'a dyn Fn(f64) -> f64;

const MINUTE: f64 = 60_000.0;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;
/// Les jours suivants examinés pour trouver un bord de plage.
const HORIZON_DAYS: i32 = 8;

pub const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// Le jour de la semaine (0 = dimanche) couvert par une plage ?
pub fn schedule_covers_weekday(day: &str, weekday: usize) -> bool {
    match day {
        "Everyday" => true,
        "Weekday" => (1..=5).contains(&weekday),
        "Weekend" => weekday == 0 || weekday == 6,
        named => WEEKDAY_NAMES.get(weekday) == Some(&named),
    }
}

/// Un jour local : son minuit (« millisecondes locales ») et son jour de semaine.
fn local_day_of(local_ms: f64) -> (f64, usize) {
    let index = (local_ms / DAY).floor();
    // Le 1er janvier 1970 était un jeudi (4).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let weekday = (index + 4.0).rem_euclid(7.0) as usize;
    (index * DAY, weekday)
}

/// Une heure locale ramenée à l'instant réel ; deux passes pour les changements d'heure.
fn to_epoch(local_ms: f64, zone: Zone) -> f64 {
    let first = local_ms - zone(local_ms) * MINUTE;
    local_ms - zone(first) * MINUTE
}

/// L'instant `now` est-il dans une des plages ? Aucune plage : oui.
pub fn is_within_schedules(schedules: &[AccessScheduleDto], now: f64, zone: Zone) -> bool {
    if schedules.is_empty() {
        return true;
    }
    let local = now + zone(now) * MINUTE;
    let (start, weekday) = local_day_of(local);
    let hour = (local - start) / HOUR;
    schedules.iter().any(|entry| {
        schedule_covers_weekday(&entry.day_of_week, weekday) && hour >= entry.start_hour && hour <= entry.end_hour
    })
}

/// Les instants où une plage commence ou s'achève, autour de `now` (non triés).
fn schedule_edges(schedules: &[AccessScheduleDto], now: f64, zone: Zone) -> Vec<f64> {
    let (today, _) = local_day_of(now + zone(now) * MINUTE);
    let mut edges = Vec::new();
    for offset in -1..=HORIZON_DAYS {
        let (start, weekday) = local_day_of(today + f64::from(offset) * DAY);
        for entry in schedules
            .iter()
            .filter(|entry| schedule_covers_weekday(&entry.day_of_week, weekday))
        {
            if entry.start_hour < 24.0 {
                edges.push(to_epoch(start + entry.start_hour * HOUR, zone));
            }
            // Borne de fin INCLUSE : fermé juste après ; une fin à 24 h ferme à minuit.
            let end = if entry.end_hour >= 24.0 {
                start + DAY
            } else {
                start + entry.end_hour * HOUR + 1.0
            };
            edges.push(to_epoch(end, zone));
        }
    }
    edges
}

/// Le prochain instant où l'accès BASCULE (ouverture ou fermeture) — rien s'il
/// ne bascule pas dans les huit jours.
pub fn next_schedule_change(schedules: &[AccessScheduleDto], now: f64, zone: Zone) -> Option<f64> {
    if schedules.is_empty() {
        return None;
    }
    let current = is_within_schedules(schedules, now, zone);
    let mut edges: Vec<f64> = schedule_edges(schedules, now, zone)
        .into_iter()
        .filter(|edge| *edge > now)
        .collect();
    edges.sort_by(f64::total_cmp);
    edges
        .into_iter()
        .find(|edge| is_within_schedules(schedules, *edge, zone) != current)
}

/// La prochaine OUVERTURE d'un compte hors plage — rien s'il est dans une
/// plage ou ne rouvre jamais.
pub fn next_schedule_opening(schedules: &[AccessScheduleDto], now: f64, zone: Zone) -> Option<f64> {
    if is_within_schedules(schedules, now, zone) {
        return None;
    }
    next_schedule_change(schedules, now, zone)
}

/// Ce que la politique Jellyfin d'un compte dit de son accès.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountAccessPolicy {
    /// Faux : Jellyfin n'a pas répondu — rien à juger, le compte n'est pas bloqué pour autant.
    pub readable: bool,
    pub is_disabled: bool,
    pub access_schedules: Vec<AccessScheduleDto>,
    /// `InvalidLoginAttemptCount` de Jellyfin (absent : inconnu).
    #[serde(default)]
    #[ts(optional)]
    pub invalid_login_attempt_count: Option<f64>,
    /// `LoginAttemptsBeforeLockout` : -1 (ou absent) = jamais.
    #[serde(default)]
    #[ts(optional)]
    pub login_attempts_before_lockout: Option<f64>,
}

/// Le compte a-t-il atteint son nombre d'essais avant blocage ?
pub fn reached_login_attempts(policy: &AccountAccessPolicy) -> bool {
    let max = policy.login_attempts_before_lockout.unwrap_or(-1.0);
    max > 0.0 && policy.invalid_login_attempt_count.unwrap_or(0.0) >= max
}

/// L'état d'accès d'un compte À L'INSTANT `now`. Politique illisible : permis
/// (une panne de Jellyfin ne met personne dehors). Désactivé l'emporte sur les plages.
pub fn account_access_of(policy: &AccountAccessPolicy, now: f64, zone: Zone) -> AccountAccessState {
    if !policy.readable {
        return AccountAccessState::Allowed;
    }
    if policy.is_disabled {
        return AccountAccessState::Disabled {
            locked_out: reached_login_attempts(policy).then_some(true),
        };
    }
    if is_within_schedules(&policy.access_schedules, now, zone) {
        return AccountAccessState::Allowed;
    }
    AccountAccessState::OutsideSchedule {
        schedules: policy.access_schedules.clone(),
        next_opening: next_schedule_opening(&policy.access_schedules, now, zone),
    }
}

/// Deux états identiques ? (une annonce ne part qu'au CHANGEMENT)
pub fn same_account_access(a: &AccountAccessState, b: &AccountAccessState) -> bool {
    a == b
}
