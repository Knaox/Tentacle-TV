//! La PAGE où l'on était en quittant — `octave/mode/octavePageResume.ts`.
//!
//! ⚠️ Lot « fl » (30/10) : une app fermée COMPLÈTEMENT qui se rouvre en Octave
//! arrive sur l'ACCUEIL d'Octave, en haut — jamais sur la dernière page. La
//! page gardée ne décide donc plus de l'arrivée ; elle reste lue (forme, clé)
//! pour qu'un retour à l'ancienne règle ne soit qu'une ligne.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::js;

/// Au-delà, la page gardée ne vaut plus : on rouvre l'accueil d'Octave.
pub const PAGE_RESUME_MAX_AGE_MS: f64 = 30.0 * 24.0 * 3_600_000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct SavedOctavePage {
    pub owner: String,
    /// `pathname` + `search` (une recherche garde sa question).
    pub path: String,
    pub scroll_top: i64,
    #[ts(type = "number")]
    pub saved_at: Value,
}

/// Une adresse d'Octave qu'on peut rouvrir (jamais une adresse hors du mode).
pub fn is_octave_path(path: &str, base_path: &str) -> bool {
    path == base_path
        || path
            .strip_prefix(base_path)
            .is_some_and(|rest| rest.starts_with('/') || rest.starts_with('?'))
}

/// La valeur brute du stockage, lue sans jamais lever.
pub fn parse_saved_octave_page(raw: Option<&str>) -> Option<SavedOctavePage> {
    let parsed: Value = serde_json::from_str(raw?).ok()?;
    let scroll = parsed
        .get("scrollTop")
        .and_then(Value::as_f64)
        .filter(|top| top.is_finite());
    Some(SavedOctavePage {
        owner: js::text(parsed.get("owner"))?.to_owned(),
        path: js::text(parsed.get("path"))?.to_owned(),
        scroll_top: scroll.map_or(0, |top| js::js_round(top).max(0.0) as i64),
        saved_at: parsed
            .get("savedAt")
            .filter(|at| at.is_number())
            .cloned()
            .unwrap_or_else(|| Value::from(0)),
    })
}

/// La page gardée vaut-elle encore pour CETTE identité (même compte, récente, dans Octave) ?
pub fn saved_page_valid(saved: Option<&SavedOctavePage>, owner: Option<&str>, now: f64, base_path: &str) -> bool {
    let (Some(saved), Some(owner)) = (saved, owner) else {
        return false;
    };
    if saved.owner != owner {
        return false;
    }
    let saved_at = saved.saved_at.as_f64().unwrap_or(0.0);
    if now - saved_at > PAGE_RESUME_MAX_AGE_MS || saved_at > now + 60_000.0 {
        return false;
    }
    is_octave_path(&saved.path, base_path)
}

/// Où arriver au lancement : TOUJOURS l'accueil d'Octave (lot « fl »).
pub fn resume_path(base_path: &str) -> &str {
    base_path
}

/// Le défilement à rejouer au lancement : aucun (l'accueil s'ouvre en haut).
pub fn resume_scroll() -> Option<i64> {
    None
}
