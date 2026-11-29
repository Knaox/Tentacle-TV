//! « Ne plus me proposer » — dans les deux modes.
//!
//! - Avec un serveur Tentacle : `POST /api/reco/feedback { itemKey, action }`,
//!   comme aujourd'hui ; c'est lui qui garde l'exclusion et recalcule la page.
//! - En direct : la liste des titres écartés est un document des PRÉFÉRENCES
//!   DU COMPTE (`accounts::write_pref_document`, rangé chez Jellyfin sous
//!   `tentacle.reco-dismissed`) — elle suit le compte sur ses appareils, et la
//!   page calculée par le cœur ne les propose plus (`DirectInputs::dismissed`,
//!   écartés APRÈS le calcul : l'ordre des autres titres ne bouge pas).
//!
//! Relié ensuite à un serveur, le serveur l'emporte : rien n'est recopié (N5).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::accounts::prefs::{PrefDocument, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::{SessionMode, TentacleError};

/// Le document des titres écartés, en direct seulement (le serveur garde les siens à lui).
pub const DISMISSED_DOCUMENT: PrefDocument = PrefDocument {
    name: "reco-dismissed",
    server_path: "/api/reco/feedback",
};

/// Au plus autant de titres écartés gardés (les plus anciens s'en vont d'abord).
pub const DISMISSED_MAX: usize = 1_000;

/// Les gestes d'aujourd'hui (`RecoFeedbackAction`, api-client) : le serveur les distingue,
/// le cœur en direct les traite tous comme « ne plus me proposer ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "DiscoveryRecoFeedbackAction")]
pub enum RecoFeedbackAction {
    Dismissed,
    NotInterested,
    AlreadySeen,
}

impl RecoFeedbackAction {
    fn wire(self) -> &'static str {
        match self {
            Self::Dismissed => "dismissed",
            Self::NotInterested => "not_interested",
            Self::AlreadySeen => "already_seen",
        }
    }
}

/// Les clés écartées, lues dans le document (`{ "keys": [...] }`) ; illisible : aucune.
pub fn read_dismissed(document: Option<&Value>) -> Vec<String> {
    document
        .and_then(|value| value.get("keys"))
        .and_then(Value::as_array)
        .map(|keys| keys.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Le document après l'ajout d'une clé : sans doublon, la plus récente en dernier, borné.
pub fn with_dismissed(keys: &[String], item_key: &str) -> Value {
    let mut next: Vec<&str> = keys.iter().map(String::as_str).filter(|key| *key != item_key).collect();
    next.push(item_key);
    let skip = next.len().saturating_sub(DISMISSED_MAX);
    json!({ "keys": next[skip..] })
}

/// Les titres écartés du compte (direct). Une préférence illisible ou injoignable ne coûte
/// pas la page : elle vaut « rien d'écarté ».
pub async fn dismissed_keys(context: &CoreContext) -> Vec<String> {
    if context.session.mode() != Some(SessionMode::Direct) {
        return Vec::new();
    }
    match read_pref_document(context, &DISMISSED_DOCUMENT).await {
        Ok(document) => read_dismissed(document.as_ref()),
        Err(_) => Vec::new(),
    }
}

/// Pose « ne plus me proposer » pour un titre.
pub async fn send_feedback(context: &CoreContext, item_key: &str, action: RecoFeedbackAction) -> Result<(), Refusal> {
    if item_key.trim().is_empty() {
        return Err(Refusal("invalid_intent"));
    }
    match context.session.mode().ok_or(Refusal("no_session"))? {
        SessionMode::Server => {
            let server = context.tentacle()?;
            let path = DISMISSED_DOCUMENT.server_path;
            let body = json!({ "itemKey": item_key, "action": action.wire() });
            let request = server.request(HttpMethod::Post, path, &[]).json(&body);
            server
                .send(request, path)
                .await
                .map_err(|error: TentacleError| Refusal::from(error))?;
            Ok(())
        }
        SessionMode::Direct => {
            let stored = read_pref_document(context, &DISMISSED_DOCUMENT).await?;
            let next = with_dismissed(&read_dismissed(stored.as_ref()), item_key);
            write_pref_document(context, &DISMISSED_DOCUMENT, &next).await?;
            Ok(())
        }
    }
}
