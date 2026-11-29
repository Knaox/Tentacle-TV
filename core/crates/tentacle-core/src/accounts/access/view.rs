//! Ce que la PAGE d'un compte bloqué dit — web, bureau, TV : la même lecture,
//! les mots dans l'espace i18n `accountAccess`. Pendant de
//! `accountAccessView.ts`. L'écriture d'une heure dans la langue de
//! l'interface (`scheduleClock`, `reopeningCopy`) reste au client : c'est le
//! formatage de sa plateforme.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::contract::AccountAccessState;
use super::rule::Zone;
use crate::family::parental::AccessScheduleDto;

/// L'ordre des plages à l'écran : les groupes de jours, puis lundi → dimanche.
pub const ACCESS_DAY_ORDER: [&str; 10] = [
    "Everyday",
    "Weekday",
    "Weekend",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Une plage à afficher : son jour, début et fin en minutes (1440 = minuit).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScheduleLine {
    pub day: String,
    pub start: f64,
    pub end: f64,
}

/// `Math.round` : au plus proche, la moitié vers le haut.
fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// Le rang d'un jour dans l'ordre de l'écran ; inconnu : avant tous (`indexOf` rend -1).
fn day_rank(day: &str) -> i32 {
    ACCESS_DAY_ORDER
        .iter()
        .position(|known| *known == day)
        .map_or(-1, |index| i32::try_from(index).unwrap_or(-1))
}

/// Les plages lisibles, dans l'ordre ; la sentinelle « jamais » (début à 24 h) n'en est pas une.
pub fn schedule_lines(schedules: &[AccessScheduleDto]) -> Vec<ScheduleLine> {
    let mut lines: Vec<ScheduleLine> = schedules
        .iter()
        .filter(|entry| entry.start_hour < 24.0 && entry.start_hour <= entry.end_hour)
        .map(|entry| ScheduleLine {
            day: entry.day_of_week.clone(),
            start: js_round(entry.start_hour * 60.0),
            end: js_round(entry.end_hour.min(24.0) * 60.0),
        })
        .collect();
    lines.sort_by(|a, b| {
        day_rank(&a.day)
            .cmp(&day_rank(&b.day))
            .then(a.start.total_cmp(&b.start))
    });
    lines
}

/// Quand Tentacle rouvre : le jour relatif (fuseau de l'APPAREIL) et l'instant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum Reopening {
    Today {
        at: f64,
    },
    Tomorrow {
        at: f64,
    },
    Later {
        at: f64,
    },
    /// Aucune plage ne s'ouvre.
    Never,
    /// Les plages ne sont pas connues.
    Unknown,
}

fn local_day(ms: f64, zone: Zone) -> f64 {
    ((ms + zone(ms) * 60_000.0) / 86_400_000.0).floor()
}

pub fn reopening_of(blocked: &AccountAccessState, now: f64, zone: Zone) -> Option<Reopening> {
    let AccountAccessState::OutsideSchedule {
        schedules,
        next_opening,
    } = blocked
    else {
        return None;
    };
    if schedules.is_empty() {
        return Some(Reopening::Unknown);
    }
    let Some(at) = *next_opening else {
        return Some(Reopening::Never);
    };
    let days = local_day(at, zone) - local_day(now, zone);
    Some(if days <= 0.0 {
        Reopening::Today { at }
    } else if days == 1.0 {
        Reopening::Tomorrow { at }
    } else {
        Reopening::Later { at }
    })
}

/// Ce que la page d'un compte bloqué montre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountAccessView {
    /// `disabled`, `lockedOut` ou `outsideSchedule`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub variant: crate::wire::FixedStr,
    /// `accountAccess:<variant>.title` et `.body`.
    pub title_key: String,
    pub body_key: String,
    pub lines: Vec<ScheduleLine>,
    pub reopening: Option<Reopening>,
}

/// La page d'un compte BLOQUÉ ; rien pour un compte permis.
pub fn account_access_view(blocked: &AccountAccessState, now: f64, zone: Zone) -> Option<AccountAccessView> {
    let (variant, lines) = match blocked {
        AccountAccessState::Allowed => return None,
        AccountAccessState::OutsideSchedule { schedules, .. } => ("outsideSchedule", schedule_lines(schedules)),
        AccountAccessState::Disabled { locked_out: Some(true) } => ("lockedOut", Vec::new()),
        AccountAccessState::Disabled { .. } => ("disabled", Vec::new()),
    };
    Some(AccountAccessView {
        variant,
        title_key: format!("{variant}.title"),
        body_key: format!("{variant}.body"),
        lines,
        reopening: reopening_of(blocked, now, zone),
    })
}
