//! Les segments de lecture, persistés au snapshot — au format RÉSOLU.
//!
//! Portage à l'identique de la part pure de `core/segments.ts` : la réponse du
//! résolveur (`GET /api/playback/segments/:itemId`, contrat v1) s'enregistre
//! TELLE QUELLE dans `meta/<itemId>/segments.json`. La garde d'écriture est
//! MINIMALE (c'est bien le contrat, pas une page d'erreur) : la relecture qui
//! fait foi vit à la lecture. Le réseau et le fichier restent à l'appelant.

use crate::offline::rules::js_json::{JsValue, js_json_parse};

/// L'adresse du résolveur pour un titre.
pub fn segments_url(server_url: &str, item_id: &str) -> String {
    format!("{server_url}/api/playback/segments/{item_id}")
}

/// Le fichier du snapshot, relatif à la racine du volume.
pub fn segments_rel_path(item_id: &str) -> String {
    format!("meta/{item_id}/segments.json")
}

/// Le corps est-il un contrat v1 plausible ? (relecture stricte côté lecture)
pub fn plausible_contract(raw: &JsValue) -> bool {
    raw.field("version").and_then(JsValue::as_number) == Some(1.0)
        && raw.field("itemId").and_then(JsValue::as_str).is_some()
        && raw.field("segments").and_then(JsValue::as_array).is_some()
}

/// Le contrat a-t-il été pris pendant une analyse serveur encore en cours ?
pub fn analysis_pending(raw: &JsValue) -> bool {
    plausible_contract(raw) && raw.field("analysisPending").and_then(JsValue::as_bool) == Some(true)
}

/// `segments.json` porte une analyse en attente : l'intro ou le générique
/// manquaient peut-être quand il a été pris — à redemander au prochain
/// démarrage en ligne. `text` : le fichier relu, `None` s'il est absent ou
/// illisible (rien à rafraîchir ici : le re-snapshot s'en charge).
pub fn segments_need_refresh(text: Option<&str>) -> bool {
    text.and_then(js_json_parse).is_some_and(|raw| analysis_pending(&raw))
}
