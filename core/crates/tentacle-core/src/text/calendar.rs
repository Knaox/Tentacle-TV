//! LE CALENDRIER CIVIL — le jour, le mois, l'année et l'heure d'un instant (grégorien proleptique,
//! l'algorithme de Howard Hinnant). Public et UNIQUE : le bureau en avait neuf copies, le moteur dix
//! privées (audit H-10) ; tout nouveau calcul de date passe par ici.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Un instant lu à l'heure de l'appareil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CivilTime {
    pub year: i64,
    /// 1 à 12.
    pub month: u32,
    /// 1 à 31.
    pub day: u32,
    /// 0 à 23.
    pub hour: u32,
    /// 0 à 59.
    pub minute: u32,
}

const DAY_MINUTES: i64 = 24 * 60;

/// Les jours depuis le 1970-01-01 → (année, mois 1-12, jour 1-31).
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// (année, mois 1-12, jour 1-31) → les jours depuis le 1970-01-01 (l'inverse de `civil_from_days`).
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let month = i64::from(month);
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Un instant (ms depuis l'époque) à l'heure de l'appareil, décalé de `offset_minutes` (à ajouter à
/// l'heure UTC). Une valeur illisible (`NaN`, infinie) vaut l'époque.
pub fn civil_time(at_ms: f64, offset_minutes: i32) -> CivilTime {
    let at_ms = if at_ms.is_finite() { at_ms } else { 0.0 };
    let local = (at_ms / 60_000.0).floor() as i64 + i64::from(offset_minutes);
    let (year, month, day) = civil_from_days(local.div_euclid(DAY_MINUTES));
    let minutes = local.rem_euclid(DAY_MINUTES);
    CivilTime {
        year,
        month,
        day,
        hour: (minutes / 60) as u32,
        minute: (minutes % 60) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_dates_go_both_ways() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_773), (2026, 11, 16));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        for days in [-800_000, -1, 0, 59, 60, 11_016, 20_773, 2_932_896] {
            let (year, month, day) = civil_from_days(days);
            assert_eq!(days_from_civil(year, month, day), days);
        }
    }

    #[test]
    fn an_instant_reads_at_the_device_hour_across_midnight() {
        // 2026-09-29T23:30:00Z : le lendemain à Paris (+120), le même jour à New York (-240).
        let at = 1_790_724_600_000.0;
        assert_eq!(
            civil_time(at, 0),
            CivilTime {
                year: 2026,
                month: 9,
                day: 29,
                hour: 23,
                minute: 30
            }
        );
        assert_eq!(
            civil_time(at, 120),
            CivilTime {
                year: 2026,
                month: 9,
                day: 30,
                hour: 1,
                minute: 30
            }
        );
        assert_eq!(
            civil_time(at, -240),
            CivilTime {
                year: 2026,
                month: 9,
                day: 29,
                hour: 19,
                minute: 30
            }
        );
        assert_eq!(
            civil_time(f64::NAN, 0),
            CivilTime {
                year: 1970,
                month: 1,
                day: 1,
                hour: 0,
                minute: 0
            }
        );
    }
}
