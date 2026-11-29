//! Les titres gardés sur l'appareil que le SERVEUR a jugés cachés à une
//! identité (`POST /api/library/visibility`, capacité `offline.verdicts`).
//!
//! Portage à l'identique de `rights/offlineHidden.ts` (offline-core).
//! Décision de Damien (20/10) : les droits s'appliquent partout. Un titre
//! gardé hors ligne AVANT le retrait d'un droit ne se lit plus ; le fichier
//! reste sur l'appareil — le droit revenu, le verdict suivant le rend.
//!
//! Le dernier verdict connu fait foi HORS LIGNE ; en ligne, chaque verdict
//! remplace le précédent. Un titre que le verdict ne nomme pas (gardé depuis)
//! n'est pas caché. La carte est indexée par identité (compte ou profil),
//! identifiants sans tirets ni casse.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_json::{JsObject, JsValue, js_json_parse};
use crate::offline::rules::js_text::js_string_cmp;

/// `{ [identité]: [titres cachés] }`, tel qu'on le range sur l'appareil.
pub type OfflineHiddenMap = JsObject<Vec<String>>;

/// La clé dans la table `settings` de la base locale : elle survit à « Vider le cache », comme les titres.
pub const OFFLINE_HIDDEN_SETTING_KEY: &str = "rights_hidden";

/// Un identifiant sans tirets ni casse.
pub(super) fn norm_id(id: &str) -> String {
    id.replace('-', "").to_lowercase()
}

/// Le verdict du serveur, réduit au seul champ lu ici (`LibraryVisibilityDto.hidden`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineVisibilityVerdict {
    pub hidden: Vec<String>,
}

/// Le stockage relu, défendu : une valeur illisible vaut une carte vide.
pub fn parse_offline_hidden(raw: Option<&str>) -> OfflineHiddenMap {
    let mut out = OfflineHiddenMap::default();
    let parsed = raw.filter(|raw| !raw.is_empty()).and_then(js_json_parse);
    let Some(value) = parsed.as_ref().and_then(JsValue::as_object) else {
        return out;
    };
    for (identity, ids) in value.iter() {
        if let Some(ids) = ids.as_array() {
            let hidden = ids.iter().filter_map(JsValue::as_str).map(norm_id).collect();
            out.set(norm_id(identity), hidden);
        }
    }
    out
}

/// Le verdict reçu pour cette identité remplace le précédent (vide : on retire l'entrée).
pub fn apply_offline_verdict(
    map: &OfflineHiddenMap,
    identity: &str,
    verdict: &OfflineVisibilityVerdict,
) -> OfflineHiddenMap {
    let key = norm_id(identity);
    // `[...new Set(…)].sort()` : sans doublon, puis l'ordre des unités UTF-16.
    let mut hidden: Vec<String> = Vec::new();
    for id in verdict.hidden.iter().map(|id| norm_id(id)) {
        if !hidden.contains(&id) {
            hidden.push(id);
        }
    }
    hidden.sort_by(|a, b| js_string_cmp(a, b));
    let mut next = map.clone();
    if hidden.is_empty() {
        next.remove(&key);
    } else {
        next.set(key, hidden);
    }
    next
}

/// Ce titre est-il caché à cette identité ?
pub fn is_offline_hidden(map: &OfflineHiddenMap, identity: Option<&str>, item_id: &str) -> bool {
    let Some(identity) = identity.filter(|identity| !identity.is_empty()) else {
        return false;
    };
    let item = norm_id(item_id);
    map.get(&norm_id(identity)).is_some_and(|hidden| hidden.contains(&item))
}

/// La liste réduite à ce que l'identité peut encore lire. `item_id` : le
/// champ `itemId` d'une entrée.
pub fn without_offline_hidden<T: Clone>(
    map: &OfflineHiddenMap,
    identity: Option<&str>,
    entries: &[T],
    item_id: impl Fn(&T) -> &str,
) -> Vec<T> {
    let listed = identity
        .filter(|identity| !identity.is_empty())
        .and_then(|identity| map.get(&norm_id(identity)))
        .is_some_and(|hidden| !hidden.is_empty());
    if !listed {
        return entries.to_vec();
    }
    entries
        .iter()
        .filter(|entry| !is_offline_hidden(map, identity, item_id(entry)))
        .cloned()
        .collect()
}

/// Deux cartes disent-elles la même chose ? (évite une écriture et un rafraîchissement pour rien)
pub fn same_offline_hidden(a: &OfflineHiddenMap, b: &OfflineHiddenMap) -> bool {
    let empty: Vec<String> = Vec::new();
    a.keys().into_iter().chain(b.keys()).all(|key| {
        let x = a.get(key).unwrap_or(&empty);
        let y = b.get(key).unwrap_or(&empty);
        x == y
    })
}
