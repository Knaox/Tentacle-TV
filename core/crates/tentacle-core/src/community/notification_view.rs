//! La PRÉSENTATION d'une notification — portage de `notificationVisual.ts`,
//! `notificationState.ts`, `notificationGroups.ts` et `notificationCenter.ts`
//! (shared) : la pastille d'état (un MOT et un TON), la famille d'icône, la
//! date relative, les groupes par période, le filtre et le compte des non lues.
//!
//! Le jour d'une notification est celui de l'APPAREIL : le client donne son
//! décalage horaire (`tzOffsetMinutes`, celui de `getTimezoneOffset` changé de
//! signe : Paris l'été = 120) — le cœur ne connaît pas le fuseau.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::family::protocol::is_family_notification_type;
use crate::offline::rules::js_date::js_date_parse;

/// Les états d'une notification, liste FERMÉE (`NOTIFICATION_STATES`) : libellé et ton.
const STATES: &[(&str, &str, &str)] = &[
    ("available", "notifications:stateAvailable", "success"),
    ("progress", "notifications:stateProgress", "info"),
    ("pending", "notifications:statePending", "neutral"),
    ("blocked", "notifications:stateBlocked", "warning"),
    ("declined", "notifications:stateDeclined", "danger"),
    ("failed", "notifications:stateFailed", "danger"),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NotificationStateMeta {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub state: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label_key: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub tone: crate::wire::FixedStr,
}

/// La pastille d'un état ; `None` : aucun état, ou un état inconnu de ce client.
pub fn state_meta(state: &Value) -> Option<NotificationStateMeta> {
    let raw = state.as_str()?;
    STATES
        .iter()
        .find(|(name, _, _)| *name == raw)
        .map(|(state, label_key, tone)| NotificationStateMeta { state, label_key, tone })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NotificationVisual {
    /// La famille de l'icône : un état, `ticket`, `family`, `watchlist`, `request`, `title`, `generic`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub glyph: crate::wire::FixedStr,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub tone: Option<crate::wire::FixedStr>,
}

/// L'icône de son ÉTAT s'il en a un, sinon celle de sa famille.
pub fn visual(kind: &str, state: &Value, target: &Value) -> NotificationVisual {
    if let Some(meta) = state_meta(state) {
        return NotificationVisual {
            glyph: meta.state,
            tone: Some(meta.tone),
        };
    }
    let target_kind = target.get("kind").and_then(Value::as_str);
    let glyph = if kind.starts_with("ticket_") {
        "ticket"
    } else if is_family_notification_type(kind) {
        "family"
    } else if kind == "watchlist_share" {
        "watchlist"
    } else if kind == "request_status" {
        "request"
    } else if kind == "library_added" || matches!(target_kind, Some("item" | "title")) {
        "title"
    } else {
        "generic"
    };
    NotificationVisual { glyph, tone: None }
}

/// La date, relative tant qu'elle est récente.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "unit", rename_all = "camelCase")]
#[ts(export)]
pub enum NotificationAgo {
    Now,
    Minutes {
        count: f64,
    },
    Hours {
        count: f64,
    },
    Days {
        count: f64,
    },
    /// Au-delà d'une semaine : la date (ms UTC), que le client écrit dans sa langue.
    Date {
        at: f64,
    },
}

fn parsed_ms(created_at: &str) -> Option<f64> {
    js_date_parse(created_at).map(|date| date.ms)
}

pub fn ago(created_at: &str, now: f64) -> NotificationAgo {
    let Some(at) = parsed_ms(created_at) else {
        return NotificationAgo::Now;
    };
    let minutes = ((now - at) / 60_000.0).floor();
    if minutes < 1.0 {
        return NotificationAgo::Now;
    }
    if minutes < 60.0 {
        return NotificationAgo::Minutes { count: minutes };
    }
    let hours = (minutes / 60.0).floor();
    if hours < 24.0 {
        return NotificationAgo::Hours { count: hours };
    }
    let days = (hours / 24.0).floor();
    if days < 7.0 {
        return NotificationAgo::Days { count: days };
    }
    NotificationAgo::Date { at }
}

/// La période d'une notification : aujourd'hui, hier, cette semaine, plus tôt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum NotificationPeriod {
    Today,
    Yesterday,
    Week,
    Earlier,
}

/// Minuit LOCAL (heure de l'appareil, d'après son décalage) d'il y a `days_back` jours, en ms UTC.
fn local_midnight(now: f64, tz_offset_minutes: f64, days_back: f64) -> f64 {
    let offset_ms = tz_offset_minutes * 60_000.0;
    let local_now = now + offset_ms;
    let local_midnight = (local_now / 86_400_000.0).floor() * 86_400_000.0;
    local_midnight - days_back * 86_400_000.0 - offset_ms
}

pub fn period_of(created_at: &str, now: f64, tz_offset_minutes: f64) -> NotificationPeriod {
    let Some(at) = parsed_ms(created_at) else {
        return NotificationPeriod::Earlier;
    };
    if at >= local_midnight(now, tz_offset_minutes, 0.0) {
        NotificationPeriod::Today
    } else if at >= local_midnight(now, tz_offset_minutes, 1.0) {
        NotificationPeriod::Yesterday
    } else if at >= local_midnight(now, tz_offset_minutes, 6.0) {
        NotificationPeriod::Week
    } else {
        NotificationPeriod::Earlier
    }
}

/// Le compte AFFICHÉ des non lues : celui du serveur, jamais moins que les non lues déjà à l'écran.
pub fn center_unread_count(server_count: Option<u32>, unread_loaded: u32) -> u32 {
    server_count.unwrap_or(0).max(unread_loaded)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_state_wins_over_the_family_of_the_notification() {
        let with_state = visual("request_status", &json!("declined"), &Value::Null);
        assert_eq!(
            with_state,
            NotificationVisual {
                glyph: "declined",
                tone: Some("danger")
            }
        );
        assert_eq!(visual("ticket_reply", &json!("nouveau"), &Value::Null).glyph, "ticket");
        assert_eq!(visual("family_invite", &Value::Null, &Value::Null).glyph, "family");
        assert_eq!(
            visual("autre", &Value::Null, &json!({ "kind": "title" })).glyph,
            "title"
        );
        assert_eq!(visual("autre", &Value::Null, &Value::Null).glyph, "generic");
    }

    #[test]
    fn relative_dates_step_from_now_to_a_date() {
        let now = 1_700_000_000_000.0;
        let iso = |ms: f64| crate::offline::rules::js_date::js_date_to_iso_string(ms).unwrap();
        assert_eq!(ago(&iso(now - 30_000.0), now), NotificationAgo::Now);
        assert_eq!(
            ago(&iso(now - 5.0 * 60_000.0), now),
            NotificationAgo::Minutes { count: 5.0 }
        );
        assert_eq!(
            ago(&iso(now - 3.0 * 3_600_000.0), now),
            NotificationAgo::Hours { count: 3.0 }
        );
        assert_eq!(
            ago(&iso(now - 2.0 * 86_400_000.0), now),
            NotificationAgo::Days { count: 2.0 }
        );
        assert!(matches!(
            ago(&iso(now - 9.0 * 86_400_000.0), now),
            NotificationAgo::Date { .. }
        ));
        assert_eq!(ago("pas une date", now), NotificationAgo::Now);
    }

    #[test]
    fn periods_follow_the_device_midnight() {
        // 13/11/2026 à 00 h 30 à Paris (UTC+1) = 12/11 à 23 h 30 UTC.
        let now = js_date_parse("2026-11-12T23:30:00Z").unwrap().ms;
        assert_eq!(period_of("2026-11-12T23:10:00Z", now, 60.0), NotificationPeriod::Today);
        assert_eq!(
            period_of("2026-11-12T22:50:00Z", now, 60.0),
            NotificationPeriod::Yesterday
        );
        // En UTC, la même heure est encore « aujourd'hui » pour les deux.
        assert_eq!(period_of("2026-11-12T22:50:00Z", now, 0.0), NotificationPeriod::Today);
        assert_eq!(period_of("2026-11-08T12:00:00Z", now, 60.0), NotificationPeriod::Week);
        assert_eq!(
            period_of("2026-11-01T12:00:00Z", now, 60.0),
            NotificationPeriod::Earlier
        );
        assert_eq!(center_unread_count(Some(2), 5), 5);
        assert_eq!(center_unread_count(None, 0), 0);
    }
}

#[cfg(test)]
mod parity_tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;

    /// L'instant des cas communs (`notificationVisual.parity.test.ts`).
    const NOW: &str = "2026-11-13T12:00:00Z";

    #[derive(Deserialize)]
    struct VisualInput {
        r#type: String,
        state: Value,
        target: Value,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct AgoInput {
        created_at: String,
    }

    #[derive(Deserialize)]
    struct UnreadInput {
        server: Option<u32>,
        visible: u32,
    }

    #[test]
    fn matches_the_typescript_rules_on_the_shared_cases() {
        for case in parity::load::<VisualInput, Value>("community/notification-visual.cases.json") {
            let input = &case.input;
            let got = json!({
                "visual": visual(&input.r#type, &input.state, &input.target),
                "state": state_meta(&input.state),
            });
            parity::assert_same_json(&got, &case.expected, &case.name);
        }
        let now = js_date_parse(NOW).unwrap().ms;
        for case in parity::load::<AgoInput, Value>("community/notification-ago.cases.json") {
            parity::assert_same_json(&ago(&case.input.created_at, now), &case.expected, &case.name);
        }
        for case in parity::load::<UnreadInput, Value>("community/notification-unread.cases.json") {
            let got = center_unread_count(case.input.server, case.input.visible);
            parity::assert_same_json(&got, &case.expected, &case.name);
        }
    }
}
