//! UN REFUS DE LA FAMILLE EN PHRASES : ce qui s'est passé, puis les essais qui restent ou l'heure du prochain. À dire à la suite.

use super::send::last_refusal;
use super::{REFUSAL_LAST_LIBRARY, REFUSAL_PHOTO_TOO_LARGE};
use crate::context::CoreContext;
use crate::text::said::Said;
use crate::text::when::{WhenStyle, format_when, is_french};

const GENERIC: &str = "familyWeb:errors.generic";

/// Les refus qui ne viennent pas du contrat de la Famille.
fn own_words(code: &str) -> Option<&'static str> {
    Some(match code {
        REFUSAL_LAST_LIBRARY => "parentalTv:libraries.keepOne",
        REFUSAL_PHOTO_TOO_LARGE => "avatars:mobile.guestPhotoTooLarge",
        "family.direct_quick_connect_off" => "familyDirect:error.quickConnectOff",
        "family.direct_guest_unverified" => "familyDirect:error.guestUnverified",
        _ if code.starts_with("jellyfin") => "familyDirect:error.unavailable",
        _ if !code.starts_with("family.") => GENERIC,
        _ => return None,
    })
}

/// « 24 décembre à 13:05 ».
fn moment(at_ms: i64, offset_minutes: i32, lang: &str) -> String {
    let write = |style| format_when(at_ms as f64, offset_minutes, lang, style);
    let at = if is_french(lang) { "à" } else { "at" };
    format!("{} {at} {}", write(WhenStyle::DayMonth), write(WhenStyle::Clock))
}

pub(super) fn refusal_text(context: &CoreContext, code: &str, offset_minutes: i32, lang: &str) -> Vec<Said> {
    if let Some(key) = own_words(code) {
        return vec![Said::key(key)];
    }
    let key = format!("family:errors.{}", code.trim_start_matches("family."));
    // Un code que cette app ne connaît pas encore : la phrase générale.
    let mut said = vec![Said::key(key.clone()).with("defaultValue", Said::key(GENERIC))];
    let last = last_refusal(context);
    if last.key != key {
        return said;
    }
    if let Some(left) = last.attempts_left {
        said.push(Said::key("family:pin.attemptsLeft").with("count", left as f64));
    } else if let Some(until) = last.until_ms {
        said.push(Said::key("familyWeb:errors.retryAt").with("date", moment(until, offset_minutes, lang)));
    }
    said
}
