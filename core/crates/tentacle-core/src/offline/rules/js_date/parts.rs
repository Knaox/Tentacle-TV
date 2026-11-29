//! Les trois MORCEAUX d'une date lue — le jour, l'heure, le fuseau — tels que
//! V8 les compose (`DayComposer`, `TimeComposer`, `TimeZoneComposer`), et le
//! compte des jours du calendrier.

use super::scan::Token;

#[derive(Default)]
pub(super) struct Day {
    pub(super) parts: Vec<i32>,
    pub(super) named_month: Option<i32>,
    pub(super) iso: bool,
}

#[derive(Default)]
pub(super) struct Time {
    pub(super) parts: Vec<i32>,
    pub(super) hour_offset: Option<i32>,
}

#[derive(Default)]
pub(super) struct Zone {
    pub(super) sign: Option<i32>,
    pub(super) hour: Option<i32>,
    pub(super) minute: Option<i32>,
}

pub(super) fn between(value: i32, low: i32, high: i32) -> bool {
    (low..=high).contains(&value)
}

impl Day {
    pub(super) fn add(&mut self, value: i32) -> bool {
        let room = self.parts.len() < 3;
        if room {
            self.parts.push(value);
        }
        room
    }

    /// (année, mois de 1 à 12, jour) ; rien si aucun nombre, mois ou jour hors bornes.
    pub(super) fn write(mut self) -> Option<(i32, i32, i32)> {
        if self.parts.is_empty() {
            return None;
        }
        // Jour et mois valent 1 par défaut — et l'année aussi, donc 2001.
        self.parts.resize(3, 1);
        let (first, second, third) = (self.parts[0], self.parts[1], self.parts[2]);
        let (mut year, month, day) = match self.named_month {
            None if self.iso || !between(first, 1, 31) => (first, second, third),
            None => (third, first, second),
            Some(month) if !between(first, 1, 31) => (first, month, second),
            Some(month) => (second, month, first),
        };
        if !self.iso {
            if between(year, 0, 49) {
                year += 2000;
            } else if between(year, 50, 99) {
                year += 1900;
            }
        }
        (between(month, 1, 12) && between(day, 1, 31)).then_some((year, month, day))
    }
}

impl Time {
    pub(super) fn is_expecting(&self, value: i32) -> bool {
        match self.parts.len() {
            1 | 2 => between(value, 0, 59),
            3 => between(value, 0, 999),
            _ => false,
        }
    }

    pub(super) fn add(&mut self, value: i32) -> bool {
        let room = self.parts.len() < 4;
        if room {
            self.parts.push(value);
        }
        room
    }

    pub(super) fn add_final(&mut self, value: i32) {
        self.add(value);
        self.parts.resize(4, 0);
    }

    /// Les millisecondes depuis minuit ; 24:00:00.000 est permis, rien d'autre au-delà de 23 h.
    pub(super) fn write(mut self) -> Option<f64> {
        self.parts.resize(4, 0);
        let (mut hour, minute, second, ms) = (self.parts[0], self.parts[1], self.parts[2], self.parts[3]);
        if let Some(offset) = self.hour_offset {
            if !between(hour, 0, 12) {
                return None;
            }
            hour = hour % 12 + offset;
        }
        let in_range = between(hour, 0, 23) && between(minute, 0, 59) && between(second, 0, 59) && between(ms, 0, 999);
        if !in_range && (hour != 24 || minute != 0 || second != 0 || ms != 0) {
            return None;
        }
        Some(f64::from(hour) * 3_600_000.0 + f64::from(minute) * 60_000.0 + f64::from(second) * 1_000.0 + f64::from(ms))
    }
}

impl Zone {
    pub(super) fn set(&mut self, offset_hours: i32) {
        self.sign = Some(if offset_hours < 0 { -1 } else { 1 });
        self.hour = Some(offset_hours.abs());
        self.minute = Some(0);
    }

    pub(super) fn is_expecting(&self, value: i32) -> bool {
        self.hour.is_some() && self.minute.is_none() && between(value, 0, 59)
    }

    pub(super) fn is_utc(&self) -> bool {
        self.hour == Some(0) && self.minute == Some(0)
    }

    /// Le décalage en secondes ; `Ok(None)` : pas de fuseau — l'heure locale.
    pub(super) fn write(self) -> Result<Option<f64>, ()> {
        let Some(sign) = self.sign else {
            return Ok(None);
        };
        // L'arithmétique non signée de V8 : un décalage absurde déborde ou est refusé.
        let hours = self.hour.unwrap_or(0).unsigned_abs().wrapping_mul(3_600);
        let total = hours.wrapping_add(self.minute.unwrap_or(0).unsigned_abs().wrapping_mul(60));
        let seconds = i32::try_from(total).map_err(|_| ())?;
        Ok(Some(f64::from(sign) * f64::from(seconds)))
    }
}

/// Les trois premiers chiffres d'une fraction de seconde, complétés de zéros.
pub(super) fn milliseconds(token: Token) -> i32 {
    let Token::Number { value, length } = token else {
        return 0;
    };
    match length {
        1 => value * 100,
        2 => value * 10,
        3 => value,
        _ => value / 10_i32.pow(u32::try_from(length.min(9) - 3).unwrap_or(0)),
    }
}

/// Les jours écoulés avant le 1er janvier d'une année, comptés depuis une
/// origine lointaine (≡ −1 modulo 400, comme V8 : les divisions restent positives).
fn days_before_year(year: i32) -> i64 {
    let shifted = i64::from(year) + 399_999;
    365 * shifted + shifted / 4 - shifted / 100 + shifted / 400
}

/// Les jours depuis 1970 d'une date du calendrier grégorien.
pub(super) fn days_from_civil(year: i32, month: i32, day: i32) -> f64 {
    const BEFORE: [i32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let from_year = days_before_year(year) - days_before_year(1970);
    let from_month = BEFORE[usize::try_from(month - 1).unwrap_or(0)] + i32::from(leap && month > 2);
    // Exact : loin sous 2^53.
    #[allow(clippy::cast_precision_loss)]
    let days = (from_year + i64::from(from_month) + i64::from(day) - 1) as f64;
    days
}
