//! Les langues d'un média (pistes audio, sous-titres) — pur.
//!
//! Portage de `streamLanguages.ts` (shared). Jellyfin rend les codes ISO 639-2,
//! souvent sous leur forme BIBLIOGRAPHIQUE (`fre`, `ger`), que
//! `Intl.DisplayNames` ne connaît pas : on les ramène au code à deux lettres.
//!
//! ⚠️ Le NOM d'une langue dans celle de l'interface (« fr » → « Français »)
//! vient d'`Intl.DisplayNames`, c'est-à-dire des données d'ICU : le cœur ne
//! les embarque pas, l'HÔTE nomme. Ce fichier porte ce qui n'en dépend pas —
//! le code ramené à deux lettres, les codes distincts d'un genre de piste,
//! dans l'ordre du fichier — et le REPLI de la règle d'origine sans
//! `Intl.DisplayNames` (Hermes, vieux moteurs) : le code en capitales,
//! lisible, jamais faux.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::choice::TrackMediaStream;
use crate::text::js_trim;

const BIBLIOGRAPHIC: [(&str, &str); 54] = [
    ("fre", "fr"),
    ("fra", "fr"),
    ("ger", "de"),
    ("deu", "de"),
    ("eng", "en"),
    ("spa", "es"),
    ("ita", "it"),
    ("por", "pt"),
    ("jpn", "ja"),
    ("kor", "ko"),
    ("chi", "zh"),
    ("zho", "zh"),
    ("dut", "nl"),
    ("nld", "nl"),
    ("rus", "ru"),
    ("ara", "ar"),
    ("hin", "hi"),
    ("swe", "sv"),
    ("nor", "no"),
    ("nob", "nb"),
    ("dan", "da"),
    ("fin", "fi"),
    ("pol", "pl"),
    ("cze", "cs"),
    ("ces", "cs"),
    ("gre", "el"),
    ("ell", "el"),
    ("tur", "tr"),
    ("heb", "he"),
    ("hun", "hu"),
    ("rum", "ro"),
    ("ron", "ro"),
    ("ukr", "uk"),
    ("tha", "th"),
    ("vie", "vi"),
    ("ind", "id"),
    ("may", "ms"),
    ("msa", "ms"),
    ("per", "fa"),
    ("fas", "fa"),
    ("slo", "sk"),
    ("slk", "sk"),
    ("ice", "is"),
    ("isl", "is"),
    ("cat", "ca"),
    ("hrv", "hr"),
    ("srp", "sr"),
    ("bul", "bg"),
    ("est", "et"),
    ("lav", "lv"),
    ("lit", "lt"),
    ("slv", "sl"),
    ("tam", "ta"),
    ("tel", "te"),
];

/// `/^[a-z]{2}(-[a-z0-9]+)?$/` : deux lettres, puis au plus UNE sous-étiquette
/// (« pt-br » ; « zh-hans-cn » n'en est pas).
fn is_short_code(code: &str) -> bool {
    let bytes = code.as_bytes();
    let Some((language, rest)) = bytes.split_at_checked(2) else {
        return false;
    };
    if !language.iter().all(u8::is_ascii_lowercase) {
        return false;
    }
    match rest {
        [] => true,
        [b'-', subtag @ ..] => {
            !subtag.is_empty()
                && subtag
                    .iter()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        }
        _ => false,
    }
}

/// Le code d'une piste ramené à deux lettres, ou `None` s'il ne dit rien (`und`).
pub fn normalize_language_code(code: Option<&str>) -> Option<String> {
    let code = js_trim(code?).to_lowercase();
    if matches!(code.as_str(), "" | "und" | "mis" | "zxx" | "mul") {
        return None;
    }
    if let Some((_, short)) = BIBLIOGRAPHIC.iter().find(|(long, _)| *long == code) {
        return Some((*short).to_owned());
    }
    is_short_code(&code).then_some(code)
}

/// Le nom de REPLI d'une langue — `languageName` sans `Intl.DisplayNames` : le
/// code à deux lettres en capitales ; un code qui ne dit rien, tel quel, en
/// capitales.
pub fn language_name_without_intl(code: &str) -> String {
    match normalize_language_code(Some(code)) {
        Some(normalized) => normalized.to_uppercase(),
        None => code.to_uppercase(),
    }
}

/// Le genre de piste dont on liste les langues.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum TrackStreamKind {
    Audio,
    Subtitle,
}

impl TrackStreamKind {
    /// La valeur de `Type` dans un flux de Jellyfin.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Audio => "Audio",
            Self::Subtitle => "Subtitle",
        }
    }
}

/// Les codes de langue distincts (à deux lettres) des pistes d'un genre, dans
/// l'ordre du fichier — ce que l'hôte nomme par `Intl.DisplayNames`.
pub fn stream_language_codes(streams: &[TrackMediaStream], kind: TrackStreamKind) -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for stream in streams {
        if stream.kind.as_deref() != Some(kind.as_str()) {
            continue;
        }
        let Some(code) = normalize_language_code(stream.language.as_deref()) else {
            continue;
        };
        if !codes.contains(&code) {
            codes.push(code);
        }
    }
    codes
}

/// `streamLanguages` sans `Intl.DisplayNames` : les mêmes codes, en capitales.
pub fn stream_languages_without_intl(streams: &[TrackMediaStream], kind: TrackStreamKind) -> Vec<String> {
    stream_language_codes(streams, kind)
        .iter()
        .map(|code| code.to_uppercase())
        .collect()
}
