//! Les clés stables d'un titre — `music/musicKeys.ts` (contrat).
//!
//! `jf:<itemId>` pour la bibliothèque, `ext:<pluginId>:<externalId>` hors
//! bibliothèque. L'identifiant externe est OPAQUE : le cœur ne l'analyse
//! jamais, il le rend tel quel à l'extension qui l'a donné.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::text::js_trim;

pub fn library_track_key(jellyfin_id: &str) -> String {
    format!("jf:{jellyfin_id}")
}

pub fn external_track_key(plugin_id: &str, id: &str) -> String {
    format!("ext:{plugin_id}:{id}")
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum ParsedTrackKey {
    #[serde(rename_all = "camelCase")]
    Library {
        jellyfin_id: String,
    },
    External {
        r#ref: ExternalRef,
    },
}

/// Une extension, et SON identifiant opaque du titre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ExternalRef {
    pub plugin_id: String,
    pub id: String,
}

/// `None` pour une clé mal formée — jamais une erreur.
pub fn parse_track_key(key: &str) -> Option<ParsedTrackKey> {
    if let Some(id) = key.strip_prefix("jf:") {
        let valid = (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        return valid.then(|| ParsedTrackKey::Library {
            jellyfin_id: id.to_owned(),
        });
    }
    let rest = key.strip_prefix("ext:")?;
    let (plugin_id, id) = rest.split_once(':').filter(|(plugin_id, _)| !plugin_id.is_empty())?;
    is_valid_external_ref(plugin_id, id).then(|| ParsedTrackKey::External {
        r#ref: ExternalRef {
            plugin_id: plugin_id.to_owned(),
            id: id.to_owned(),
        },
    })
}

/// Un identifiant d'extension (`[a-z0-9][a-z0-9-]{0,63}`) et un identifiant
/// externe imprimable, sans espace, borné (il voyage dans des URL).
pub fn is_valid_external_ref(plugin_id: &str, id: &str) -> bool {
    let plugin_char = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    let plugin_ok = (1..=64).contains(&plugin_id.len())
        && plugin_id.bytes().next().is_some_and(plugin_char)
        && plugin_id.bytes().all(|b| plugin_char(b) || b == b'-');
    let id_ok =
        (1..=200).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._~:@-".contains(&b));
    plugin_ok && id_ok
}

/// Un MBID bien formé (UUID), normalisé en minuscules ; `None` sinon.
pub fn normalize_mbid(value: &Value) -> Option<String> {
    let lowered = js_trim(value.as_str()?).to_lowercase();
    let groups: Vec<&str> = lowered.split('-').collect();
    let shaped = groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, len)| {
            group.len() == len && group.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        });
    shaped.then_some(lowered)
}
