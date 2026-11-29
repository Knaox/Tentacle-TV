//! La LECTURE d'une date, mot à mot : la forme ISO d'ECMAScript d'abord,
//! puis la lecture « héritée » de V8, qui reprend là où l'ISO s'arrête.

use super::parts::{Day, Time, Zone, between, milliseconds};
use super::scan::{Keyword, Scanner, Token};

pub(super) enum Iso {
    /// La forme ISO commençait bien, puis déraille : ce n'est pas une date.
    Invalid,
    /// Lue en entier.
    Done,
    /// Pas (ou plus) la forme ISO : la lecture héritée reprend à ce mot.
    Unhandled(Token),
}

/// La forme d'ECMAScript : `[+-yy]yyyy[-MM[-DD]][THH:mm[:ss[.sss]][Z|±HH:mm]]`.
pub(super) fn parse_iso(scanner: &mut Scanner, day: &mut Day, time: &mut Time, zone: &mut Zone) -> Iso {
    if let Some(sign) = scanner.peek().sign() {
        let sign_token = scanner.take();
        let Some(year) = scanner.peek().fixed_number(6) else {
            return Iso::Unhandled(sign_token);
        };
        scanner.take();
        if sign < 0 && year == 0 {
            return Iso::Unhandled(sign_token);
        }
        day.add(sign * year);
    } else if let Some(year) = scanner.peek().fixed_number(4) {
        scanner.take();
        day.add(year);
    } else {
        return Iso::Unhandled(scanner.take());
    }
    for range in [12, 31] {
        if !scanner.skip_symbol('-') {
            break;
        }
        match scanner.peek().fixed_number(2) {
            Some(value) if between(value, 1, range) => day.add(value),
            _ => return Iso::Unhandled(scanner.take()),
        };
        scanner.take();
    }
    if !scanner.peek().is_time_separator() {
        if scanner.peek() != Token::End {
            return Iso::Unhandled(scanner.take());
        }
    } else {
        scanner.take();
        if parse_iso_time(scanner, time, zone).is_none() || scanner.peek() != Token::End {
            return Iso::Invalid;
        }
    }
    // Sans fuseau : une date seule est en UTC, une date avec heure est locale.
    if zone.hour.is_none() && time.parts.is_empty() {
        zone.set(0);
    }
    day.iso = true;
    Iso::Done
}

/// Deux chiffres exactement, de 0 à `high`.
fn two_digits(scanner: &mut Scanner, high: i32) -> Option<i32> {
    let value = scanner
        .peek()
        .fixed_number(2)
        .filter(|value| between(*value, 0, high))?;
    scanner.take();
    Some(value)
}

fn parse_iso_time(scanner: &mut Scanner, time: &mut Time, zone: &mut Zone) -> Option<()> {
    let hour = two_digits(scanner, 24)?;
    // 24:00[:00[.000]] seulement : rien d'autre ne commence par 24.
    let limit = if hour == 24 { 0 } else { 59 };
    time.add(hour);
    if !scanner.skip_symbol(':') {
        return None;
    }
    time.add(two_digits(scanner, limit)?);
    if scanner.skip_symbol(':') {
        time.add(two_digits(scanner, limit)?);
        if scanner.skip_symbol('.') {
            let fraction = scanner.peek();
            fraction.number().filter(|value| hour != 24 || *value == 0)?;
            scanner.take();
            time.add(milliseconds(fraction));
        }
    }
    if scanner.peek().is_keyword_z() {
        scanner.take();
        zone.set(0);
    } else if let Some(sign) = scanner.peek().sign() {
        scanner.take();
        zone.sign = Some(sign);
        if let Some(hour_minute) = scanner.peek().fixed_number(4) {
            scanner.take();
            let (hour, minute) = (hour_minute / 100, hour_minute % 100);
            if !between(hour, 0, 23) || !between(minute, 0, 59) {
                return None;
            }
            (zone.hour, zone.minute) = (Some(hour), Some(minute));
        } else {
            zone.hour = Some(two_digits(scanner, 23)?);
            if !scanner.skip_symbol(':') {
                return None;
            }
            zone.minute = Some(two_digits(scanner, 59)?);
        }
    }
    Some(())
}

/// La lecture héritée, mot à mot ; `None` : ce n'est pas une date.
pub(super) fn parse_legacy(
    scanner: &mut Scanner,
    first: Token,
    day: &mut Day,
    time: &mut Time,
    zone: &mut Zone,
) -> Option<()> {
    let mut has_read_number = !day.parts.is_empty();
    let mut token = first;
    while token != Token::End {
        match token {
            Token::Number { value, .. } => {
                has_read_number = true;
                if scanner.skip_symbol(':') {
                    if scanner.skip_symbol(':') {
                        // « n:: » : l'heure, sans minutes.
                        if !time.parts.is_empty() {
                            return None;
                        }
                        time.add(value);
                        time.add(0);
                    } else {
                        if !time.add(value) {
                            return None;
                        }
                        if scanner.peek() == Token::Symbol('.') {
                            scanner.take();
                        }
                    }
                } else if scanner.skip_symbol('.') && time.is_expecting(value) {
                    time.add(value);
                    scanner.peek().number()?;
                    time.add_final(milliseconds(scanner.take()));
                } else if zone.is_expecting(value) {
                    zone.minute = Some(value);
                } else if time.is_expecting(value) {
                    time.add_final(value);
                    // L'heure finie : la fin, un blanc, « Z » ou un signe — rien d'autre.
                    let after = scanner.peek();
                    let allowed = matches!(after, Token::End | Token::WhiteSpace) || after.is_keyword_z();
                    if !allowed && after.sign().is_none() {
                        return None;
                    }
                } else {
                    if !day.add(value) {
                        return None;
                    }
                    scanner.skip_symbol('-');
                }
            }
            Token::Keyword { kind, value, .. } => match kind {
                Keyword::AmPm if !time.parts.is_empty() => time.hour_offset = Some(value),
                Keyword::MonthName => {
                    day.named_month = Some(value);
                    scanner.skip_symbol('-');
                }
                Keyword::TimeZoneName if has_read_number => zone.set(value),
                // Un mot inconnu : refusé après un nombre, ou collé au nombre qui le suit.
                _ if has_read_number || scanner.peek().number().is_some() => return None,
                _ => {}
            },
            Token::Symbol(_) if token.sign().is_some() && (zone.is_utc() || !time.parts.is_empty()) => {
                // Un décalage, seulement après « UTC » ou une heure.
                zone.sign = token.sign();
                let (hours, length) = match scanner.peek() {
                    Token::Number { value, length } => {
                        scanner.take();
                        (value, length)
                    }
                    _ => (0, 0),
                };
                has_read_number = true;
                (zone.hour, zone.minute) = match length {
                    _ if scanner.peek() == Token::Symbol(':') => (Some(hours), None),
                    1 | 2 => (Some(hours), Some(0)),
                    3 | 4 => (Some(hours / 100), Some(hours % 100)),
                    _ => return None,
                };
            }
            // Un signe ou une « ) » de trop après un nombre.
            Token::Symbol('+' | '-' | ')') if has_read_number => return None,
            _ => {}
        }
        token = scanner.take();
    }
    Some(())
}
