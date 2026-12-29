//! CE QUI SE GARDE POUR L'OUVERTURE — la dernière réponse des lectures du premier écran (`Read::launch`),
//! rangée par le moteur lui-même quand elle passe la porte. À l'ouverture suivante, un client la demande
//! d'UN coup (`freshness/launch`), la montre sans silhouette, puis chaque lecture se rafraîchit derrière.
//!
//! La base, ses bornes et ses règles sont celles du miroir du lancement (`session::launch_mirror`) : par
//! séance, quatorze jours, 512 Kio par réponse, effacé à la déconnexion, jamais une réponse lue hors ligne.
//! Le bureau garde ses propres pages au même endroit, sous ses noms : seuls les clients de la porte JSON
//! passent ici.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::key::IntentKey;
use super::reads::{READS, Read};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::launch_mirror;

/// Une réponse du dernier lancement : la question telle qu'elle avait été posée, et ce qu'elle rendait.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "FreshnessKept")]
pub struct LaunchKept {
    #[ts(type = "unknown")]
    pub intent: Value,
    #[ts(type = "unknown")]
    pub data: Value,
    pub saved_at_ms: i64,
}

fn owner(context: &CoreContext) -> Option<String> {
    let view = context.session.current()?.view();
    Some(launch_mirror::owner(&view.server_url, &view.user_id))
}

/// La réponse écrite d'une intention, entre `"data":` et la dernière accolade. La porte écrit `status`,
/// `domain`, `type`, puis `data`.
pub(super) fn data_of(reply: &str) -> Option<&str> {
    reply.split_once(",\"data\":")?.1.strip_suffix('}')
}

/// Garde cette réponse si l'intention est du premier écran. Rien ne se dit d'un échec : la prochaine
/// ouverture montrera ses silhouettes.
pub(crate) fn keep(context: &CoreContext, intent_json: &str, reply: &str) {
    // La plupart des intentions n'en sont pas : leur texte n'est pas relu pour rien.
    if !READS.iter().any(|read| read.launch && names(intent_json, read)) {
        return;
    }
    let Ok(intent) = serde_json::from_str::<Value>(intent_json) else {
        return;
    };
    let launch = IntentKey::of_json(&intent)
        .and_then(|key| key.find(READS, |read| read.key))
        .is_some_and(|read| read.launch);
    if !launch || crate::connectivity::offline_now(context) {
        return;
    }
    let (Some(owner), Some(data)) = (owner(context), data_of(reply)) else {
        return;
    };
    let slot = launch_mirror::door_slot(&intent.to_string());
    let _ = launch_mirror::write(&context.storage, &owner, &slot, data, context.now_ms());
}

/// Le texte d'une intention porte-t-il le `type` de cette lecture ? (sans le lire en entier)
fn names(intent_json: &str, read: &Read) -> bool {
    let of_type = read.key.split(['.', ':']).nth(1).unwrap_or_default();
    intent_json.contains(&format!("\"{of_type}\""))
}

/// Tout ce que cette séance a gardé par la porte.
pub fn kept(context: &CoreContext) -> Result<Vec<LaunchKept>, Refusal> {
    let Some(owner) = owner(context) else {
        return Ok(Vec::new());
    };
    let rows =
        launch_mirror::door_slots(&context.storage, &owner, context.now_ms()).map_err(|error| Refusal(error.code()))?;
    Ok(rows
        .into_iter()
        .filter_map(|(intent, data, saved_at_ms)| {
            Some(LaunchKept {
                intent: serde_json::from_str(&intent).ok()?,
                data: serde_json::from_str(&data).ok()?,
                saved_at_ms,
            })
        })
        .collect())
}
