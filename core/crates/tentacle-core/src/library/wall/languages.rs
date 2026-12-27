//! LES LANGUES où filtrer une bibliothèque, telles qu'elles s'écrivent dans la langue de l'interface.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::remote::fetch::Remote;
use crate::library::remote::languages::{LanguageOption, library_languages};
use crate::offline::rules::local_playback::language_display_name;
use crate::playback::tracks::language_name_without_intl;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallLanguage {
    /// Le code que le filtre attend (« fr »).
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallLanguages {
    pub audio: Vec<WallLanguage>,
    pub subtitle: Vec<WallLanguage>,
}

fn named(options: Vec<LanguageOption>, locale: &str) -> Vec<WallLanguage> {
    let name = |code: &str| match language_display_name(Some(code), locale) {
        Some(name) => name.to_owned(),
        None => language_name_without_intl(code),
    };
    options
        .into_iter()
        .map(|option| WallLanguage {
            name: name(&option.code),
            code: option.code,
        })
        .collect()
}

pub async fn languages(context: &CoreContext, library: &str, locale: &str) -> Result<Option<WallLanguages>, Refusal> {
    let remote = Remote::open(context)?;
    Ok(library_languages(&remote, library).await?.map(|found| WallLanguages {
        audio: named(found.audio, locale),
        subtitle: named(found.subtitle, locale),
    }))
}
