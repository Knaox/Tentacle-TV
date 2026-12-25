//! Les LISTES des préférences de pistes : les langues proposées et les modes
//! de sous-titres.
//!
//! Portage à l'identique des constantes de `preferences.ts` (shared).
//! ⚠️ Les codes et les valeurs sont RANGÉS (préférences du compte, API) : ils
//! ne se renomment jamais.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Le mode des sous-titres d'une préférence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SubtitleMode {
    None,
    Always,
    Forced,
    Signs,
}

/// La préférence « VO » : la langue originale DU TITRE, quelle qu'elle soit —
/// le japonais d'un animé, l'anglais d'un film américain. Jellyfin 12 la donne
/// (`OriginalLanguage` sur la fiche, `IsOriginal` sur la piste) ; plus ancien,
/// il ne la connaît pas et la piste par défaut du fichier reste choisie.
pub const ORIGINAL_AUDIO_LANG: &str = "original";

/// Une langue proposée : son code rangé, son libellé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrackLanguageOption {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub code: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label: crate::wire::FixedStr,
}

const fn language(code: &'static str, label: &'static str) -> TrackLanguageOption {
    TrackLanguageOption { code, label }
}

/// Les langues proposées, dans l'ordre de l'affichage. `fre-vff` et `fre-vfq`
/// sont des VARIANTES : une langue, puis ce que dit le titre de la piste.
pub const LANGUAGES: [TrackLanguageOption; 39] = [
    language(ORIGINAL_AUDIO_LANG, "VO (langue originale)"),
    language("fre", "Français"),
    language("fre-vff", "Français VFF"),
    language("fre-vfq", "Français VFQ"),
    language("eng", "English"),
    language("jpn", "Japonais"),
    language("ger", "Allemand"),
    language("spa", "Espagnol"),
    language("ita", "Italien"),
    language("por", "Portugais"),
    language("rus", "Russe"),
    language("kor", "Coréen"),
    language("chi", "Chinois"),
    language("ara", "Arabe"),
    language("pol", "Polonais"),
    language("dut", "Néerlandais"),
    language("cze", "Tchèque"),
    language("hin", "Hindi"),
    language("tha", "Thaï"),
    language("swe", "Suédois"),
    language("nor", "Norvégien"),
    language("fin", "Finnois"),
    language("tur", "Turc"),
    language("hun", "Hongrois"),
    language("rum", "Roumain"),
    language("gre", "Grec"),
    language("dan", "Danois"),
    language("heb", "Hébreu"),
    language("vie", "Vietnamien"),
    language("ind", "Indonésien"),
    language("may", "Malais"),
    language("ukr", "Ukrainien"),
    language("bul", "Bulgare"),
    language("hrv", "Croate"),
    language("srp", "Serbe"),
    language("cat", "Catalan"),
    language("tam", "Tamoul"),
    language("tel", "Télougou"),
    language("per", "Persan"),
];

/// Un mode de sous-titres proposé : sa valeur rangée, son libellé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SubtitleModeOption {
    pub value: SubtitleMode,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label: crate::wire::FixedStr,
}

/// Les modes de sous-titres proposés, dans l'ordre de l'affichage.
pub const SUBTITLE_MODES: [SubtitleModeOption; 4] = [
    SubtitleModeOption {
        value: SubtitleMode::None,
        label: "Désactivés",
    },
    SubtitleModeOption {
        value: SubtitleMode::Always,
        label: "Toujours affichés",
    },
    SubtitleModeOption {
        value: SubtitleMode::Forced,
        label: "Forcés uniquement",
    },
    SubtitleModeOption {
        value: SubtitleMode::Signs,
        label: "Panneaux et chansons",
    },
];
