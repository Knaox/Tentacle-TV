//! Les langues et les modes de sous-titres qu'on propose d'office pour une bibliothèque. ⚠️ Les codes traversent : le serveur et la
//! copie de l'appareil les gardent.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::text::said::Said;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryPrefChoice {
    /// Vide : aucune langue — le fichier décide (audio), ou pas de sous-titres.
    pub code: String,
    pub label: Said,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryPrefChoices {
    pub audio: Vec<LibraryPrefChoice>,
    pub subtitles: Vec<LibraryPrefChoice>,
    pub modes: Vec<LibraryPrefChoice>,
}

const LANGUAGES: [(&str, &str); 12] = [
    ("fre", "langFr"),
    ("fre-vff", "langFrVff"),
    ("fre-vfq", "langFrVfq"),
    ("eng", "langEn"),
    ("jpn", "langJa"),
    ("ger", "langDe"),
    ("spa", "langEs"),
    ("ita", "langIt"),
    ("por", "langPt"),
    ("rus", "langRu"),
    ("kor", "langKo"),
    ("chi", "langZh"),
];
/// « VO » : la langue originale DU TITRE. Pour l'audio seulement : un sous-titre « en VO » ne voudrait rien dire.
const ORIGINAL: (&str, &str) = ("original", "langOriginal");
const MODES: [(&str, &str); 4] = [
    ("none", "modeDisabled"),
    ("always", "modeAlwaysOn"),
    ("forced", "modeForcedOnly"),
    ("signs", "modeSignsSongs"),
];

pub fn choices() -> LibraryPrefChoices {
    let made = |list: &[(&str, &str)]| {
        let choice = |(code, key): &(&str, &str)| LibraryPrefChoice {
            code: (*code).to_owned(),
            label: Said::key(format!("preferences:{key}")),
        };
        list.iter().map(choice).collect::<Vec<_>>()
    };
    let mut audio = made(&[("", "default"), ORIGINAL]);
    audio.extend(made(&LANGUAGES));
    let mut subtitles = made(&[("", "none")]);
    subtitles.extend(made(&LANGUAGES));
    LibraryPrefChoices {
        audio,
        subtitles,
        modes: made(&MODES),
    }
}
