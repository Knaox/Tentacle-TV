//! LES LANGUES PAR BIBLIOTHÈQUE — `useLibraryPreferences`, `useSetLibraryPreference`,
//! `useDeleteLibraryPreference` (« Langues de lecture par bibliothèque » des Réglages) : pour chaque
//! bibliothèque, la langue audio, celle des sous-titres et le mode de sous-titres choisis d'office.
//! Gardées par le serveur Tentacle (`/api/preferences/…`, `account.serverPreferences`) ; sans
//! serveur, refusé. Chaque geste rend la liste relue.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;

/// La préférence d'une bibliothèque (`LibraryPreference`). ⚠️ Codes et modes sont rangés chez
/// le serveur : ils ne se renomment pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryPreference {
    pub library_id: String,
    #[serde(default)]
    pub audio_lang: Option<String>,
    #[serde(default)]
    pub subtitle_lang: Option<String>,
    /// `none`, `always`, `forced` ou `signs`.
    #[serde(default = "no_subtitles")]
    pub subtitle_mode: String,
}

fn no_subtitles() -> String {
    "none".to_owned()
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum LibraryPrefsIntent {
    LibraryPrefs,
    LibraryPrefSet {
        library_id: String,
        #[serde(default)]
        audio_lang: Option<String>,
        #[serde(default)]
        subtitle_lang: Option<String>,
        subtitle_mode: String,
    },
    LibraryPrefReset {
        library_id: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum LibraryPrefsAnswer {
    LibraryPrefs { preferences: Vec<LibraryPreference> },
}

/// La liste du serveur ; une ligne illisible est laissée de côté.
pub fn preferences_of(value: &Value) -> Vec<LibraryPreference> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| serde_json::from_value(row.clone()).ok())
        .collect()
}

/// Un identifiant dans un chemin : lettres, chiffres, `-` et `_` passent tels quels.
fn segment(id: &str) -> String {
    id.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c.to_string(),
            other => format!("%{:02X}", other as u32 & 0xff),
        })
        .collect()
}

async fn read(context: &CoreContext) -> Result<Vec<LibraryPreference>, Refusal> {
    Ok(preferences_of(
        &context.tentacle()?.get::<Value>("/api/preferences/").await?,
    ))
}

pub async fn handle_library_prefs(
    context: &CoreContext,
    intent: LibraryPrefsIntent,
) -> Result<LibraryPrefsAnswer, Refusal> {
    match intent {
        LibraryPrefsIntent::LibraryPrefs => {}
        LibraryPrefsIntent::LibraryPrefSet {
            library_id,
            audio_lang,
            subtitle_lang,
            subtitle_mode,
        } => {
            let path = format!("/api/preferences/{}", segment(&library_id));
            let body = json!({ "audioLang": audio_lang, "subtitleLang": subtitle_lang, "subtitleMode": subtitle_mode });
            context.tentacle()?.write(HttpMethod::Put, &path, Some(&body)).await?;
        }
        LibraryPrefsIntent::LibraryPrefReset { library_id } => {
            let path = format!("/api/preferences/{}", segment(&library_id));
            context
                .tentacle()?
                .write(HttpMethod::Delete, &path, None::<&Value>)
                .await?;
        }
    }
    Ok(LibraryPrefsAnswer::LibraryPrefs {
        preferences: read(context).await?,
    })
}
