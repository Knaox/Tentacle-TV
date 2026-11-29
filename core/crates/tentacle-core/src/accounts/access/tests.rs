//! L'accès du compte, face aux cas communs écrits par le TypeScript
//! (`accountAccess.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::*;
use crate::family::parental::AccessScheduleDto;
use crate::family::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Op {
    Contract,
    Covers {
        day: String,
    },
    Schedules {
        schedules: Vec<AccessScheduleDto>,
        now: f64,
        zone: ZoneSpec,
    },
    Access {
        policy: AccountAccessPolicy,
        now: f64,
        zone: ZoneSpec,
    },
    Body {
        #[serde(default)]
        body: Value,
    },
    View {
        blocked: AccountAccessState,
        now: f64,
        zone: ZoneSpec,
    },
}

fn run(op: Op) -> Value {
    match op {
        Op::Contract => value!({
            "route": ACCOUNT_ACCESS_ROUTE, "error": ACCOUNT_ACCESS_ERROR, "closeCode": ACCOUNT_ACCESS_CLOSE_CODE,
            "refusals": ACCOUNT_CONNECT_REFUSALS, "days": ACCESS_DAY_ORDER,
        }),
        Op::Covers { day } => json(
            (0..7)
                .map(|weekday| schedule_covers_weekday(&day, weekday))
                .collect::<Vec<_>>(),
        ),
        Op::Schedules { schedules, now, zone } => {
            let zone = |ms: f64| zone.offset_at(ms);
            value!({
                "within": is_within_schedules(&schedules, now, &zone),
                "change": next_schedule_change(&schedules, now, &zone),
                "opening": next_schedule_opening(&schedules, now, &zone),
                "lines": schedule_lines(&schedules),
            })
        }
        Op::Access { policy, now, zone } => {
            let zone = |ms: f64| zone.offset_at(ms);
            let access = account_access_of(&policy, now, &zone);
            value!({
                "lockedOut": reached_login_attempts(&policy),
                "same": same_account_access(&access, &AccountAccessState::Allowed),
                "access": access,
            })
        }
        Op::Body { body } => value!({
            "blocked": is_blocked_account_access(&body),
            "refusal": account_access_refusal_of(&body),
            "connect": account_connect_refusal_of(&body),
        }),
        Op::View { blocked, now, zone } => {
            let zone = |ms: f64| zone.offset_at(ms);
            json(account_access_view(&blocked, now, &zone))
        }
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("accounts/access.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

#[test]
fn a_jellyfin_outage_locks_nobody_out() {
    let policy = AccountAccessPolicy {
        readable: false,
        is_disabled: true,
        access_schedules: Vec::new(),
        invalid_login_attempt_count: None,
        login_attempts_before_lockout: None,
    };
    assert_eq!(account_access_of(&policy, 0.0, &|_| 0.0), AccountAccessState::Allowed);
}
