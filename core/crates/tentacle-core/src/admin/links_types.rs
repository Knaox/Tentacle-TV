//! Les types du verdict des liens (`serverLinksContract.ts`, `serverLinksVerdict.ts`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminLinkProbe")]
pub struct LinkProbe {
    pub result: String,
    pub http_status: Option<u16>,
    pub version: Option<String>,
    pub cors: Option<bool>,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminLinksTentacle")]
pub struct LinksTentacle {
    pub url: Option<String>,
    pub source: Option<String>,
    pub probe: Option<LinkProbe>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminLinksDirect")]
pub struct LinksDirect {
    pub enabled: bool,
    pub public_url: Option<String>,
    pub private_url: Option<String>,
    pub public_probe: Option<LinkProbe>,
    pub private_probe: Option<LinkProbe>,
}

/// `GET /api/admin/server-links` (`ServerLinksReport`), réduit à ce que la règle lit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminServerLinksReport")]
pub struct ServerLinksReport {
    pub tentacle: LinksTentacle,
    pub direct: LinksDirect,
    #[serde(default)]
    pub legacy_clients_relayed: Option<bool>,
}

/// Une adresse vérifiée, telle que l'écran la montre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminLinkEndpointVerdict")]
pub struct LinkEndpointVerdict {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub role: crate::wire::FixedStr,
    pub url: Option<String>,
    pub probe: Option<LinkProbe>,
    /// `neutral`, `warning`, `success`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub tone: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub issues: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminLinkCheckVerdict")]
pub struct LinkCheckVerdict {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub id: crate::wire::FixedStr,
    /// `done`, `todo`, `attention`, `unknown`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub state: crate::wire::FixedStr,
    pub endpoints: Vec<LinkEndpointVerdict>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub notes: Vec<&'static str>,
}

/// Une adresse montrée SANS les soucis déjà dits ailleurs (la phrase d'une
/// recommandation : `LinkEndpointLine.tsx`, `hideIssues`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkEndpointShown {
    /// `neutral`, `warning`, `success`.
    pub tone: &'static str,
    pub issues: Vec<&'static str>,
}

impl LinkEndpointVerdict {
    /// Ses soucis moins ceux de `hidden` ; s'il en perd, le ton suit ce qui reste
    /// (un souci : `warning` ; sinon ce que la sonde a trouvé).
    pub fn shown_without(&self, hidden: &[&str]) -> LinkEndpointShown {
        let issues: Vec<&'static str> = self.issues.iter().copied().filter(|i| !hidden.contains(i)).collect();
        let tone = if issues.len() == self.issues.len() {
            self.tone
        } else if !issues.is_empty() {
            "warning"
        } else if self.probe.as_ref().is_some_and(|p| p.result == "ok") {
            "success"
        } else {
            "neutral"
        };
        LinkEndpointShown { tone, issues }
    }
}
