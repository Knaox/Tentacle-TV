//! « Jellyfin est-il REVENU ? » — le verdict d'une sonde de
//! `/System/Info/Public`. Portage à l'identique de `classifyProbe` et
//! `classifyAuthProbe` (`apps/backend/src/services/jellyfinHealthProbe.ts`).
//!
//! La règle : un serveur n'est revenu que s'il rend son `Id`. Le serveur
//! d'attente de Jellyfin 10.11 rend un 200 SANS `Id` pendant son démarrage
//! (mesuré, `docs/PANNE-JELLYFIN.md`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProbeVerdict {
    Ok,
    Starting,
    Fail,
}

/// Le verdict d'une réponse de `/System/Info/Public`.
pub fn classify_probe(status: i32, body: &str) -> ProbeVerdict {
    if status == 503 {
        return ProbeVerdict::Starting;
    }
    if !(200..300).contains(&status) {
        return ProbeVerdict::Fail;
    }
    match serde_json::from_str::<Value>(body) {
        Ok(info) => match info.get("Id").and_then(Value::as_str) {
            Some(id) if !id.is_empty() => ProbeVerdict::Ok,
            _ => ProbeVerdict::Starting,
        },
        Err(_) => ProbeVerdict::Fail,
    }
}

/// Le verdict de la deuxième preuve, l'appel authentifié : il répond (même
/// par un refus du jeton) → Jellyfin sert ; 503 → il démarre encore.
pub fn classify_auth_probe(status: i32) -> ProbeVerdict {
    if status == 503 {
        return ProbeVerdict::Starting;
    }
    if (200..300).contains(&status) || status == 401 || status == 403 {
        ProbeVerdict::Ok
    } else {
        ProbeVerdict::Fail
    }
}
