//! Ce que dit la carte TMDB (`tmdbKey.ts`) : l'indice sur la forme de la clé
//! tapée, l'avis d'un test ou d'un enregistrement (ton, clé `adminMetadata:`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminMetadataNotice")]
pub struct MetadataNotice {
    /// `success`, `error`, `warning`, `info`.
    pub tone: String,
    pub key: String,
}

fn notice(tone: &str, key: &str) -> MetadataNotice {
    MetadataNotice {
        tone: tone.to_owned(),
        key: key.to_owned(),
    }
}

/// `v4-token` (un jeton de lecture v4 collé à la place de la clé v3), `format`, ou rien.
pub fn tmdb_key_hint(raw: &str) -> Option<&'static str> {
    let key = raw.trim();
    if key.is_empty() {
        return None;
    }
    let lower = key.to_ascii_lowercase();
    let bare = lower.strip_prefix("bearer").map(str::trim_start).unwrap_or(&lower);
    if bare.starts_with("eyj") {
        return Some("v4-token");
    }
    (!(key.len() == 32 && key.chars().all(|c| c.is_ascii_hexdigit()))).then_some("format")
}

/// L'avis d'un test : son résultat (`valid`…) ou le code du refus du serveur.
pub fn test_notice(outcome: &str, saved: bool) -> MetadataNotice {
    match outcome {
        "valid" => notice("success", if saved { "testValidSaved" } else { "testValid" }),
        "invalid" | "tmdb-key-invalid" => notice("error", if saved { "testInvalidSaved" } else { "testInvalid" }),
        "unreachable" | "tmdb-unreachable" => notice("warning", "testUnreachable"),
        "unsupported" => notice("info", "testUnsupported"),
        _ => notice("error", "testFailed"),
    }
}

/// L'avis d'un enregistrement refusé.
pub fn save_notice(code: &str) -> MetadataNotice {
    match code {
        "tmdb-key-invalid" => notice("error", "saveInvalid"),
        "tmdb-unreachable" => notice("warning", "saveUnreachable"),
        _ => notice("error", "saveFailed"),
    }
}
