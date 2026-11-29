//! `Date.parse` à la manière de V8 (le moteur du bureau, et celui où tournent
//! les cas de parité) : d'abord la forme ISO d'ECMAScript, puis la lecture
//! « héritée », très tolérante — c'est elle qui lit les dates HTTP (RFC 9110 :
//! `Sun, 06 Nov 1994 08:49:37 GMT`, et les formes RFC 850 et asctime).
//!
//! Portage de `dateparser-inl.h` : mêmes mots, mêmes règles, mêmes refus.
//! Une seule chose ne se porte pas : une date SANS fuseau se lit, en
//! JavaScript, dans le fuseau de l'appareil. Le cœur ne le connaît pas ; il
//! rend alors les champs lus comme une heure locale (`local`), à l'appelant
//! de dire ce qu'il en fait.

mod iso;
mod parts;
mod read;
mod scan;

pub use iso::js_date_to_iso_string;

use parts::{Day, Time, Zone, between, days_from_civil};
use read::{Iso, parse_iso, parse_legacy};
use scan::Scanner;

/// Une date lue : `ms` depuis 1970 en UTC — ou, si `local`, l'heure lue comme
/// si elle était UTC, faute de connaître le fuseau de l'appareil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JsParsedDate {
    pub ms: f64,
    pub local: bool,
}

/// `Date.parse(text)` ; `None` là où JavaScript rend `NaN`.
pub fn js_date_parse(text: &str) -> Option<JsParsedDate> {
    let mut scanner = Scanner::new(text);
    let (mut day, mut time, mut zone) = (Day::default(), Time::default(), Zone::default());
    match parse_iso(&mut scanner, &mut day, &mut time, &mut zone) {
        Iso::Invalid => return None,
        Iso::Done => {}
        Iso::Unhandled(token) => parse_legacy(&mut scanner, token, &mut day, &mut time, &mut zone)?,
    }
    let (year, month, date) = day.write()?;
    let time_ms = time.write()?;
    let offset = zone.write().ok()?;
    // Au-delà, V8 n'a plus de jour — et la borne des dates est dépassée de loin.
    if !between(year, -300_000, 300_000) {
        return None;
    }
    let local_ms = days_from_civil(year, month, date) * 86_400_000.0 + time_ms;
    let ms = local_ms - offset.unwrap_or(0.0) * 1_000.0;
    // `TimeClip` : ±100 000 000 jours autour de 1970.
    (ms.abs() <= 8.64e15).then_some(JsParsedDate {
        ms,
        local: offset.is_none(),
    })
}

#[cfg(test)]
mod tests;
