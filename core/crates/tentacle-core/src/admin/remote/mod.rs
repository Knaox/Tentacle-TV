//! Le verdict du test d'ouverture — une seule règle, lue par l'assistant
//! d'installation ET par « Accès à distance » : par service, ce qui marche,
//! et la cause PROBABLE de ce qui ne marche pas (espace i18n `remoteAccess`,
//! `cause_<clé>`). Portage de `packages/shared/src/remoteAccess/remoteVerdict.ts`
//! (parité : `core/parity/admin/remoteVerdict.cases.json`).

pub mod plan;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Le résultat d'une cible, pour une famille d'adresses (`RemoteCheckItem`), rendu tel quel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RemoteCheckItem {
    pub service: String,
    pub scheme: String,
    pub port: u32,
    pub host: Option<String>,
    pub family: u8,
    pub verdict: String,
    pub http_status: Option<u16>,
    pub certificate_expires: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RemotePublicIp {
    pub v4: Option<String>,
    pub v6: Option<String>,
}

/// Ce qu'a donné la demande de test (`RemoteCheckReport`), réduit à ce que la règle lit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RemoteCheckReport {
    pub outcome: String,
    pub public_ip: RemotePublicIp,
    pub items: Vec<RemoteCheckItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RemoteServiceVerdict {
    pub service: String,
    /// `secure`, `exposed_http`, `attention`, `unreachable`, `not_checked`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub state: crate::wire::FixedStr,
    /// `success`, `danger`, `warning`, `neutral`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub tone: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub causes: Vec<&'static str>,
    pub items: Vec<RemoteCheckItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RemoteVerdict {
    pub services: Vec<RemoteServiceVerdict>,
    /// `cgnat_suspected`, `double_nat`, `none` ; `null` : rien pour en juger.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub cgnat: Option<crate::wire::FixedStr>,
}

fn ipv4_parts(host: &str) -> Option<[u32; 4]> {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut out = [0_u32; 4];
    for (slot, part) in out.iter_mut().zip(&parts) {
        if part.is_empty() || part.len() > 3 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *slot = part.parse().ok()?;
    }
    Some(out)
}

/// 10/8, 172.16/12, 192.168/16 — les réseaux d'un domicile (`portPlan.ts`).
pub fn is_private_ipv4(host: &str) -> bool {
    match ipv4_parts(host) {
        Some(parts) if parts.iter().all(|p| *p <= 255) => {
            let [a, b, _, _] = parts;
            a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168)
        }
        _ => false,
    }
}

/// 100.64.0.0/10 : la plage du partage d'adresse par l'opérateur (RFC 6598).
/// Comme le TypeScript : seul le deuxième octet est borné.
fn is_shared_address_space(ip: &str) -> bool {
    ipv4_parts(ip).is_some_and(|[a, b, _, _]| a == 100 && (64..=127).contains(&b))
}

/// L'adresse WAN de la box face à celle vue d'Internet : différente ou dans
/// 100.64/10, une adresse partagée (CGNAT) ; privée, un autre routeur devant.
pub fn cgnat_from_router_wan(public_ipv4: Option<&str>, router_wan_ip: Option<&str>) -> Option<&'static str> {
    let wan = router_wan_ip.map(crate::text::js_trim).filter(|wan| !wan.is_empty())?;
    if is_shared_address_space(wan) {
        return Some("cgnat_suspected");
    }
    if is_private_ipv4(wan) {
        return Some("double_nat");
    }
    let public = public_ipv4.filter(|ip| !ip.is_empty())?;
    Some(if wan == public { "none" } else { "cgnat_suspected" })
}

fn cause_of(item: &RemoteCheckItem) -> Option<&'static str> {
    Some(match item.verdict.as_str() {
        "timeout" => "port_not_forwarded",
        "refused" | "unreachable" => "wrong_target",
        "wrong_service" => "other_service",
        "http_error" => match item.http_status {
            Some(502..=504) => "proxy_upstream",
            _ => "other_service",
        },
        "tls_self_signed" | "tls_expired" | "tls_name_mismatch" | "tls_untrusted" | "tls_error" => "certificate",
        "dns_mismatch" => "dns_elsewhere",
        "dns_error" => "dns_missing",
        "not_testable" => "ipv6_not_testable",
        _ => return None,
    })
}

fn is_ok(item: &RemoteCheckItem) -> bool {
    item.verdict == "open" || item.verdict == "redirect"
}

/// La cause lue avec ses voisines : la même cible en IPv4, HTTPS dans la même famille.
fn cause_in_context(item: &RemoteCheckItem, items: &[RemoteCheckItem]) -> Option<&'static str> {
    let cause = cause_of(item);
    if cause != Some("port_not_forwarded") {
        return cause;
    }
    if item.family == 6
        && items
            .iter()
            .any(|o| o.family == 4 && o.scheme == item.scheme && o.port == item.port && is_ok(o))
    {
        return Some("ipv6_firewall");
    }
    if item.scheme == "http"
        && items
            .iter()
            .any(|o| o.family == item.family && o.scheme == "https" && o.verdict == "open")
    {
        return Some("http_port_closed");
    }
    cause
}

fn tone_of(state: &str) -> &'static str {
    match state {
        "secure" => "success",
        "exposed_http" => "danger",
        "attention" | "unreachable" => "warning",
        _ => "neutral",
    }
}

fn service_verdict(service: &str, items: Vec<RemoteCheckItem>, cgnat: Option<&'static str>) -> RemoteServiceVerdict {
    let tested: Vec<&RemoteCheckItem> = items.iter().filter(|i| i.verdict != "not_testable").collect();
    let exposed = tested.iter().any(|i| i.scheme == "http" && i.verdict == "open");
    let secure = tested.iter().any(|i| i.scheme == "https" && i.verdict == "open");
    // Un ensemble ordonné par première apparition, comme un `Set` de JavaScript.
    let mut causes: Vec<&'static str> = Vec::new();
    for item in items.iter().filter(|item| !is_ok(item)) {
        if let Some(cause) = cause_in_context(item, &items).filter(|cause| !causes.contains(cause)) {
            causes.push(cause);
        }
    }
    if let Some(nat) = cgnat.filter(|nat| *nat == "cgnat_suspected" || *nat == "double_nat")
        && causes.contains(&"port_not_forwarded")
        && !causes.contains(&nat)
    {
        causes.push(nat);
    }
    let state = if tested.is_empty() {
        "not_checked"
    } else if exposed {
        "exposed_http"
    } else if secure {
        "secure"
    } else if tested.iter().any(|i| is_ok(i))
        || causes
            .iter()
            .any(|c| matches!(*c, "certificate" | "proxy_upstream" | "other_service"))
    {
        "attention"
    } else {
        "unreachable"
    };
    RemoteServiceVerdict {
        service: service.to_owned(),
        state,
        tone: tone_of(state),
        causes,
        items,
    }
}

pub fn remote_verdict(report: Option<&RemoteCheckReport>, router_wan_ip: Option<&str>) -> RemoteVerdict {
    let public = report.and_then(|report| report.public_ip.v4.as_deref());
    let cgnat = cgnat_from_router_wan(public, router_wan_ip);
    let items: &[RemoteCheckItem] = match report {
        Some(report) if report.outcome == "done" => &report.items,
        _ => &[],
    };
    let services = ["tentacle", "jellyfin"]
        .into_iter()
        .map(|service| {
            service_verdict(
                service,
                items.iter().filter(|i| i.service == service).cloned().collect(),
                cgnat,
            )
        })
        // Jellyfin n'apparaît que s'il avait une cible (lecture directe publique).
        .filter(|verdict| verdict.service == "tentacle" || !verdict.items.is_empty())
        .collect();
    RemoteVerdict { services, cgnat }
}
