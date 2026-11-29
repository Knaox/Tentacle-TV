//! Numéros de saison et d'épisode dénormalisés dans `item_meta` (schéma v5).
//!
//! Portage à l'identique de la part pure de `core/episodeNumbers.ts` : lire
//! `IndexNumber` et `ParentIndexNumber` d'un DTO Jellyfin brut. Le catalogue
//! hors ligne regroupe les épisodes par saison et les trie par numéro : ces
//! deux entiers vivent en base, posés à la mise en file puis confirmés par le
//! snapshot — ou rattrapés depuis les `item.json` déjà sur le disque. La base
//! et le disque restent à l'appelant.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_json::{JsValue, js_json_parse};

/// Les deux numéros d'un épisode ; `null` : le DTO ne le porte pas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineEpisodeNumbers {
    /// `IndexNumber` : le numéro de l'épisode.
    pub index: Option<f64>,
    /// `ParentIndexNumber` : le numéro de la saison.
    pub parent: Option<f64>,
}

impl OfflineEpisodeNumbers {
    /// Rien à écrire : un film n'a pas de numéro d'épisode, ou le JSON est illisible.
    pub fn is_empty(&self) -> bool {
        self.index.is_none() && self.parent.is_none()
    }
}

/// Le fichier du DTO d'un titre, relatif à la racine du volume.
pub fn item_json_rel_path(item_id: &str) -> String {
    format!("meta/{item_id}/item.json")
}

/// Octets UTF-8 → texte, comme `TextDecoder` : U+FFFD sur une séquence
/// invalide, et la marque d'ordre d'octets de tête retirée.
pub(super) fn decode_utf8(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    text.strip_prefix('\u{FEFF}').unwrap_or(&text).to_owned()
}

/// L'entier, ou rien. Les DTO rendent parfois un flottant là où on attend un entier.
fn as_integer(value: Option<&JsValue>) -> Option<f64> {
    value
        .and_then(JsValue::as_number)
        .filter(|number| number.is_finite())
        .map(f64::trunc)
}

/// `IndexNumber` et `ParentIndexNumber` d'un `item.json` (octets UTF-8).
pub fn episode_numbers_of(item_json: &[u8]) -> OfflineEpisodeNumbers {
    let dto = js_json_parse(&decode_utf8(item_json));
    let field = |key| as_integer(dto.as_ref().and_then(|dto| dto.field(key)));
    OfflineEpisodeNumbers {
        index: field("IndexNumber"),
        parent: field("ParentIndexNumber"),
    }
}
