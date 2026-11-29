//! Le PLAN de l'accès à distance — portage de `portPlan.ts` et
//! `exposurePlan.ts` (parité : `core/parity/admin/remotePlan.cases.json`) :
//! les ports à rediriger sur la box, la joignabilité dite d'un mot, les
//! adresses publiques proposées, ce qui manque à la lecture directe.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{RemoteCheckReport, remote_verdict};

/// Les ports que le service de test sait sonder.
pub const CHECK_FIXED_PORTS: [i64; 5] = [80, 443, 3000, 8096, 8920];

pub fn is_checkable_port(port: f64) -> bool {
    port.fract() == 0.0 && (CHECK_FIXED_PORTS.contains(&(port as i64)) || (1024.0..=49151.0).contains(&port))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PortRule {
    pub external: u32,
    pub internal: u32,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub protocol: crate::wire::FixedStr,
    /// `proxy`, `tentacle`, `jellyfin`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub target: crate::wire::FixedStr,
    /// `https`, `http_redirect`, `tentacle`, `jellyfin`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub purpose: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub optional: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PortPlanInput {
    /// `caddy`, `traefik`, `other`, `none`.
    pub proxy: String,
    pub host_port: u32,
    pub jellyfin_host_port: Option<u32>,
    pub direct_play_public: bool,
}

fn rule(port: u32, target: &'static str, purpose: &'static str) -> PortRule {
    PortRule {
        external: port,
        internal: port,
        protocol: "TCP",
        target,
        purpose,
        optional: None,
    }
}

/// Avec un mandataire : 443 et 80 vers lui ; sans : le port de Tentacle, et
/// celui de Jellyfin (facultatif tant que la lecture directe n'est pas publique).
pub fn plan_ports(input: &PortPlanInput) -> Vec<PortRule> {
    if input.proxy != "none" {
        return vec![rule(443, "proxy", "https"), rule(80, "proxy", "http_redirect")];
    }
    let mut rules = vec![rule(input.host_port, "tentacle", "tentacle")];
    if let Some(port) = input.jellyfin_host_port.filter(|port| *port != 0) {
        let optional = (!input.direct_play_public).then_some(true);
        rules.push(PortRule {
            optional,
            ..rule(port, "jellyfin", "jellyfin")
        });
    }
    rules
}

/// `open`, `closed`, `unknown`, `no_service`, `disabled`.
pub fn reachability_of(report: Option<&RemoteCheckReport>, enabled: bool, online: Option<bool>) -> &'static str {
    if !enabled {
        return "disabled";
    }
    // Le service ne répond pas : on le dit tout de suite, sans attendre un test.
    if online == Some(false) && report.map(|r| r.outcome.as_str()) != Some("done") {
        return "no_service";
    }
    let Some(report) = report else { return "unknown" };
    match report.outcome.as_str() {
        "service_unavailable" => return "no_service",
        "done" => {}
        _ => return "unknown",
    }
    let verdict = remote_verdict(Some(report), None);
    match verdict
        .services
        .iter()
        .find(|s| s.service == "tentacle")
        .map(|s| s.state)
    {
        None | Some("not_checked") => "unknown",
        Some("secure" | "exposed_http") => "open",
        Some(_) => "closed",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SuggestedPublicUrls {
    pub tentacle: Option<String>,
    pub jellyfin: Option<String>,
}

/// Sans mandataire, d'après l'adresse publique : `http://IP:port` (IPv6 entre crochets).
pub fn suggested_public_urls(
    proxy: &str,
    public_ip: Option<&str>,
    host_port: u32,
    jellyfin_port: Option<u32>,
) -> SuggestedPublicUrls {
    let Some(ip) = public_ip.filter(|ip| proxy == "none" && !ip.is_empty()) else {
        return SuggestedPublicUrls {
            tentacle: None,
            jellyfin: None,
        };
    };
    let host = if ip.contains(':') {
        format!("[{ip}]")
    } else {
        ip.to_owned()
    };
    SuggestedPublicUrls {
        tentacle: Some(format!("http://{host}:{host_port}")),
        jellyfin: jellyfin_port
            .filter(|p| *p != 0)
            .map(|port| format!("http://{host}:{port}")),
    }
}

/// Ce qui manque au brouillon de la lecture directe.
pub fn direct_play_issues(
    enabled: bool,
    private_url: &str,
    public_enabled: bool,
    public_url: &str,
) -> Vec<&'static str> {
    let mut issues = Vec::new();
    if enabled && crate::text::js_trim(private_url).is_empty() {
        issues.push("private_missing");
    }
    if enabled && public_enabled && crate::text::js_trim(public_url).is_empty() {
        issues.push("public_missing");
    }
    issues
}

/// Ce que montre la section « Accès à distance », d'un coup.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RemotePlanView {
    pub ports: Vec<PortRule>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub reachability: crate::wire::FixedStr,
    pub suggested: SuggestedPublicUrls,
    pub verdict: super::RemoteVerdict,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RemotePlanInput {
    #[serde(flatten)]
    pub ports: PortPlanInput,
    #[serde(default)]
    pub report: Option<RemoteCheckReport>,
    pub check_enabled: bool,
    #[serde(default)]
    pub check_online: Option<bool>,
    #[serde(default)]
    pub router_wan_ip: Option<String>,
}

pub fn remote_plan(input: &RemotePlanInput) -> RemotePlanView {
    let report = input.report.as_ref();
    let public_ip = report.and_then(|r| r.public_ip.v4.as_deref());
    RemotePlanView {
        ports: plan_ports(&input.ports),
        reachability: reachability_of(report, input.check_enabled, input.check_online),
        suggested: suggested_public_urls(
            &input.ports.proxy,
            public_ip,
            input.ports.host_port,
            input.ports.jellyfin_host_port,
        ),
        verdict: remote_verdict(report, input.router_wan_ip.as_deref()),
    }
}
