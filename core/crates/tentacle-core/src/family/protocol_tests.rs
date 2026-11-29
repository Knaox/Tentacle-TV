//! Le protocole et la lecture des refus, face aux cas communs écrits par le
//! TypeScript (`familyProtocol.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::profile_refusal::{ProfileRefusal, profile_refusal_of, refusal_reloads_profiles};
use super::protocol::*;
use super::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Op {
    ErrorTable,
    Constants,
    IsFamilyErrorCode {
        #[serde(default)]
        value: Value,
    },
    FamilyErrorOf {
        #[serde(default)]
        source: Value,
    },
    IsProfileEndedReply {
        #[serde(default)]
        source: Value,
    },
    FamilyErrorKey {
        code: String,
    },
    Notification {
        #[serde(rename = "type")]
        kind: String,
    },
    ProfileRefusalOf {
        status: i64,
        #[serde(default)]
        body: Value,
    },
}

fn run(op: Op) -> Value {
    match op {
        Op::ErrorTable => json(family_error_codes().collect::<Vec<_>>()),
        Op::Constants => value!({
            "notificationTypes": FAMILY_NOTIFICATION_TYPES,
            "closeCode": FAMILY_PROFILE_ENDED_CLOSE_CODE,
            "pushPrefKey": FAMILY_PUSH_PREF_KEY,
        }),
        Op::IsFamilyErrorCode { value } => json(is_family_error_code(&value)),
        Op::FamilyErrorOf { source } => json(family_error_of(&source)),
        Op::IsProfileEndedReply { source } => json(is_profile_ended_reply(&source)),
        Op::FamilyErrorKey { code } => json(family_error_key(&code)),
        Op::Notification { kind } => value!({
            "known": is_family_notification_type(&kind),
            "key": family_notification_key(&kind),
        }),
        Op::ProfileRefusalOf { status, body } => {
            let refusal = profile_refusal_of(status, &body);
            value!({ "reloads": refusal_reloads_profiles(&refusal), "refusal": refusal })
        }
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/protocol.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

#[test]
fn only_a_revoked_pairing_unpairs() {
    let ended = value!({ "message": "x", "revoked": true, "profileEnded": true });
    assert_eq!(profile_refusal_of(401, &ended), ProfileRefusal::Ended);
    assert_eq!(
        profile_refusal_of(401, &value!({ "revoked": true })),
        ProfileRefusal::Unpaired
    );
    // Un serveur muet ou saturé ne conclut rien : on réessaie.
    assert_eq!(profile_refusal_of(503, &Value::Null), ProfileRefusal::Offline);
    assert_eq!(family_error_status("family.pin_locked"), Some(423));
}
