//! Les LANGUES audio et de sous-titres d'une bibliothèque, telles que Jellyfin
//! 12 les rend dans `/Items/Filters2`. Portage à l'identique de
//! `packages/api-client/src/hooks/libraryLanguages.ts`.
//!
//! DÉTECTION PAR CAPACITÉ, pas par numéro de version : un Jellyfin qui ne rend
//! pas ces listes ne sait pas filtrer par langue (10.10, 10.11) — il IGNORERAIT
//! le paramètre et rendrait tout. `None` dit donc « n'affichez pas le filtre ».

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::fetch::Remote;
use crate::jellyfin::JellyfinError;
use crate::playback::tracks::normalize_language_code;

/// Une langue filtrable : son code normalisé (« fr »), et les codes tels que
/// Jellyfin les connaît (« fre », « fra ») — ce qu'on lui renvoie.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LanguageOption {
    pub code: String,
    pub values: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryLanguages {
    pub audio: Vec<LanguageOption>,
    pub subtitle: Vec<LanguageOption>,
}

fn group(entries: Option<&Vec<Value>>) -> Vec<LanguageOption> {
    let mut groups: Vec<LanguageOption> = Vec::new();
    for entry in entries.into_iter().flatten() {
        let Some(raw) = entry.get("Value").and_then(Value::as_str).map(crate::text::js_trim) else {
            continue;
        };
        if raw.is_empty() {
            continue;
        }
        let code = normalize_language_code(Some(raw)).unwrap_or_else(|| raw.to_lowercase());
        match groups.iter_mut().find(|option| option.code == code) {
            Some(option) if !option.values.iter().any(|value| value == raw) => option.values.push(raw.to_owned()),
            Some(_) => {}
            None => groups.push(LanguageOption {
                code,
                values: vec![raw.to_owned()],
            }),
        }
    }
    groups
}

/// Les langues d'une réponse de `Filters2` ; `None` : ce Jellyfin ne sait pas filtrer.
pub fn parse_library_languages(raw: &Value) -> Option<LibraryLanguages> {
    let audio = raw.get("AudioLanguages").and_then(Value::as_array);
    let subtitle = raw.get("SubtitleLanguages").and_then(Value::as_array);
    if audio.is_none() && subtitle.is_none() {
        return None;
    }
    Some(LibraryLanguages {
        audio: group(audio),
        subtitle: group(subtitle),
    })
}

/// Ce que le catalogue envoie pour la langue choisie : TOUS ses codes Jellyfin. Rien sans choix.
pub fn language_values(options: &[LanguageOption], code: Option<&str>) -> Option<Vec<String>> {
    let code = code.filter(|code| !code.is_empty())?;
    options
        .iter()
        .find(|option| option.code == code)
        .map(|option| option.values.clone())
}

pub async fn library_languages(remote: &Remote, library_id: &str) -> Result<Option<LibraryLanguages>, JellyfinError> {
    let raw: Value = remote
        .get(
            "/Items/Filters2",
            &[
                ("userId", remote.user_id.as_str()),
                ("parentId", library_id),
                ("includeItemTypes", "Movie,Series"),
                ("recursive", "true"),
            ],
        )
        .await?;
    Ok(parse_library_languages(&raw))
}
