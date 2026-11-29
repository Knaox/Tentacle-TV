//! Les droits d'un compte face au TypeScript, sur les cas communs, puis par la porte.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::door::user_rights_catalog;
use super::*;
use crate::family::iso_date::js_date_parse;
use crate::family::parental::AccessScheduleDto;
use crate::family::testing::{assert_parity, host_at};
use crate::parity;

type Local = [u32; 6];

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    Catalog,
    Path {
        name: String,
        params: BTreeMap<String, String>,
    },
    Parse {
        #[serde(default)]
        body: Value,
    },
    AgainstOptions {
        patch: Map<String, Value>,
        options: UserRightsOptions,
    },
    AllowAt {
        schedules: Vec<AccessScheduleDto>,
        local: Local,
    },
    SelfLockout {
        patch: Map<String, Value>,
        local: Local,
    },
}

/// L'heure locale du cas, lue comme une heure UTC (décalage nul) : le mois de JavaScript part de 0.
fn moment([year, month, day, hour, minute, second]: Local) -> LocalMoment {
    let iso = format!("{year:04}-{:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z", month + 1);
    #[allow(clippy::cast_precision_loss)]
    LocalMoment::at(js_date_parse(&iso).expect("une date") as f64, 0.0)
}

fn sorted(mut keys: Vec<&'static str>) -> Value {
    keys.sort_unstable();
    json!(keys)
}

fn run(op: Op) -> Value {
    match op {
        Op::Catalog => serde_json::to_value(user_rights_catalog()).expect("du JSON"),
        Op::Path { name, params } => json!({ "path": user_rights_path(&name, &params).ok() }),
        Op::Parse { body } => match parse_user_rights_patch(&body) {
            PatchParse::Refused { fields, .. } => json!({ "ok": false, "fields": sorted(fields) }),
            accepted @ PatchParse::Accepted { .. } => serde_json::to_value(accepted).expect("du JSON"),
        },
        Op::AgainstOptions { patch, options } => sorted(patch_against_options(&patch, &options)),
        Op::AllowAt { schedules, local } => json!(schedules_allow_at(&schedules, moment(local))),
        Op::SelfLockout { patch, local } => sorted(self_lockout_keys(&patch, moment(local))),
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("accounts/userRights.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

#[test]
fn every_right_names_a_distinct_field_of_the_jellyfin_policy() {
    let mut names: Vec<&str> = USER_RIGHTS_FIELDS.iter().map(|spec| spec.jellyfin).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), USER_RIGHTS_FIELDS.len());
    assert!(user_rights_field("isHidden").is_none() && user_rights_field("isDisabled").is_some());
}

#[test]
fn the_minute_counts_the_second_does_not() {
    // Jeudi 12 novembre 2026, 20 h 30 min 59 s, à Paris (UTC + 1) : 19 h 30 UTC.
    let now = 1_794_511_859_000.0;
    let paris = LocalMoment::at(now, 60.0);
    assert_eq!((paris.weekday, paris.hour), (4, 20.5));
    // Un fuseau à l'ouest fait reculer le jour.
    assert_eq!(LocalMoment::at(1_794_441_600_000.0, -300.0).weekday, 3);
}

#[test]
fn the_rights_answer_through_the_door() {
    // 2026-11-09 (lundi) 08:30 UTC.
    let host = host_at(1_794_213_000_000);
    let ask = |intent: Value| {
        let mut intent = intent;
        intent["domain"] = json!("accounts");
        host.ask(intent)
    };
    let catalog = ask(json!({ "type": "userRights" }));
    assert_eq!(catalog["data"]["fields"].as_array().map(Vec::len), Some(25));
    assert_eq!(
        ask(json!({ "type": "userRightsPath", "name": "read", "params": { "userId": "a b" } }))["data"],
        "/api/admin/users/a%20b/rights"
    );
    assert_eq!(
        ask(json!({ "type": "userRightsPath", "name": "read" })),
        json!({ "status": "refused", "code": "user_rights_path_param_missing" })
    );
    let parsed = ask(json!({ "type": "userRightsParse", "body": { "blockedTags": [" a ", "a"], "isDisabled": 1 } }));
    assert_eq!(parsed["data"], json!({ "ok": false, "fields": ["isDisabled"] }));
    let weekend = json!([{ "dayOfWeek": "Weekend", "startHour": 0, "endHour": 24 }]);
    let patch = json!({ "accessSchedules": weekend, "isAdministrator": false });
    // À Paris un lundi matin : les plages du week-end l'excluent.
    let locked = ask(json!({ "type": "userRightsSelfLockout", "patch": patch, "zone": { "offsetMinutes": 60 } }));
    assert_eq!(locked["data"], json!(["isAdministrator", "accessSchedules"]));
}
