//! La parité du verdict d'accès à distance avec le TypeScript (`remoteVerdict.parity.test.ts`).

use serde::Deserialize;
use serde_json::Value;

use super::{RemoteCheckReport, remote_verdict};
use crate::parity;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    report: Option<RemoteCheckReport>,
    router_wan_ip: Option<String>,
}

#[test]
fn verdict_matches_typescript() {
    for case in parity::load::<Input, Value>("admin/remoteVerdict.cases.json") {
        let rendered = remote_verdict(case.input.report.as_ref(), case.input.router_wan_ip.as_deref());
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
    parity::assert_door_parity("admin", "remoteVerdict", "admin/remoteVerdict.cases.json", 25);
}

#[test]
fn plan_matches_typescript() {
    use super::plan::*;
    for case in parity::load::<Value, Value>("admin/remotePlan.cases.json") {
        let i = &case.input;
        let s = |k: &str| i[k].as_str().map(str::to_owned);
        let n = |k: &str| i[k].as_u64().map(|v| v as u32);
        let b = |k: &str| i[k].as_bool();
        let rendered = match i["kind"].as_str().unwrap() {
            "ports" => {
                let input: PortPlanInput = serde_json::from_value(i.clone()).unwrap();
                serde_json::to_value(plan_ports(&input)).unwrap()
            }
            "reach" => {
                let report: Option<RemoteCheckReport> = serde_json::from_value(i["report"].clone()).unwrap();
                Value::from(reachability_of(report.as_ref(), b("enabled").unwrap(), b("online")))
            }
            "urls" => {
                let urls = suggested_public_urls(
                    &s("proxy").unwrap(),
                    s("publicIp").as_deref(),
                    n("hostPort").unwrap(),
                    n("jellyfinPort"),
                );
                serde_json::to_value(urls).unwrap()
            }
            "direct" => serde_json::to_value(direct_play_issues(
                b("enabled").unwrap(),
                &s("privateUrl").unwrap(),
                b("publicEnabled").unwrap(),
                &s("publicUrl").unwrap(),
            ))
            .unwrap(),
            _ => Value::from(is_checkable_port(i["port"].as_f64().unwrap())),
        };
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
}
