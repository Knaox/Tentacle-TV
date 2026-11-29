//! Le dernier mot du serveur sur le droit `keepOffline` de chaque compte de
//! l'appareil, retenu pour le hors ligne : sans serveur on ne peut pas
//! reposer la question. Seul le mot dit à la session DU COMPTE compte (jamais
//! celui d'un profil : `offline_owner.rs`).
//!
//! Portage à l'identique de `rights/keepRightMemory.ts` (offline-core).
//! `{ [compte]: vrai | faux }`, identifiants sans tirets ni casse. Le cœur ne
//! lit ni n'écrit le stockage : il reçoit la valeur lue, rend celle à écrire.
//!
//! ⚠️ La clé est traversée par une chaîne : jamais renommée.

use super::offline_hidden::norm_id;
use crate::offline::rules::js_json::{JsObject, JsValue, js_json_parse};

pub const OFFLINE_KEEP_RIGHT_KEY: &str = "tentacle_offline_keep_right";

/// Le stockage relu, défendu : illisible, ou autre chose qu'un objet, vaut une table vide.
fn parse(raw: Option<&str>) -> JsObject<bool> {
    let mut out = JsObject::default();
    let parsed = raw.filter(|raw| !raw.is_empty()).and_then(js_json_parse);
    let Some(value) = parsed.as_ref().and_then(JsValue::as_object) else {
        return out;
    };
    for (id, right) in value.iter() {
        if let Some(right) = right.as_bool() {
            out.set(norm_id(id), right);
        }
    }
    out
}

/// Le dernier mot retenu pour ce compte ; `None` s'il n'a jamais été dit.
pub fn last_keep_right(raw: Option<&str>, account_id: Option<&str>) -> Option<bool> {
    let account_id = account_id.filter(|id| !id.is_empty())?;
    parse(raw).get(&norm_id(account_id)).copied()
}

/// La valeur à écrire après un nouveau mot ; `None` s'il ne change rien (pas d'écriture pour rien).
pub fn remember_keep_right(raw: Option<&str>, account_id: &str, right: bool) -> Option<String> {
    let mut map = parse(raw);
    let key = norm_id(account_id);
    if map.get(&key) == Some(&right) {
        return None;
    }
    map.set(key, right);
    serde_json::to_string(&map).ok()
}
