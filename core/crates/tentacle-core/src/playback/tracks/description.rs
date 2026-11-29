//! Le libellé d'une piste tel que Jellyfin le compose (`DisplayTitle` :
//! « English - SUBRIP - External », « Français - Dolby Digital+ - 5.1 - Par
//! défaut », parfois « … (AC3) ») dit en deux lignes, comme le lecteur
//! d'Apple : la langue (ou le nom) en titre, le format et les drapeaux en
//! détail, avec des noms qu'un humain lit — « SRT », « Dolby Digital »,
//! « Externe » —, plus des codes de codec en capitales.
//!
//! Portage à l'identique de `trackDescription.ts` (shared) : les panneaux du
//! lecteur de l'app mobile et les menus du lecteur du web étroit la lisent.
//! Rien n'y dépend d'`Intl` : les mots des drapeaux sont donnés par l'appelant.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_text::is_word_char;
use crate::text::{is_js_whitespace, js_trim};

/// Les mots de l'interface pour les trois drapeaux d'une piste.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrackWords {
    pub default: String,
    pub forced: String,
    pub external: String,
}

/// Le libellé en deux lignes ; sans détail, la seconde est absente.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrackDescription {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
}

/// Le nom lisible d'un codec, par son nom en capitales.
const CODEC_NAMES: [(&str, &str); 19] = [
    ("SUBRIP", "SRT"),
    ("SRT", "SRT"),
    ("ASS", "ASS"),
    ("SSA", "SSA"),
    ("PGSSUB", "PGS"),
    ("PGS", "PGS"),
    ("DVDSUB", "VobSub"),
    ("DVBSUB", "DVB"),
    ("WEBVTT", "WebVTT"),
    ("VTT", "WebVTT"),
    ("AC3", "Dolby Digital"),
    ("EAC3", "Dolby Digital+"),
    ("TRUEHD", "Dolby TrueHD"),
    ("DTS", "DTS"),
    ("AAC", "AAC"),
    ("FLAC", "FLAC"),
    ("OPUS", "Opus"),
    ("MP3", "MP3"),
    ("VORBIS", "Vorbis"),
];

fn codec_name(part: &str) -> Option<&'static str> {
    let upper = part.to_uppercase();
    CODEC_NAMES
        .iter()
        .find(|(codec, _)| *codec == upper)
        .map(|(_, name)| *name)
}

fn flag_word<'a>(part: &str, words: &'a TrackWords) -> Option<&'a str> {
    match part.to_lowercase().as_str() {
        "default" => Some(&words.default),
        "forced" => Some(&words.forced),
        "external" => Some(&words.external),
        _ => None,
    }
}

/// `(libellé, codec)` d'un libellé qui finit par « (CODEC) » ; `None` sinon.
/// Comme `/^(.*?)\s*\((\w+)\)$/` : le libellé s'arrête aux blancs qui
/// précèdent la parenthèse, et ne passe jamais une fin de ligne (le « . » de
/// l'expression).
pub fn trailing_codec(label: &str) -> Option<(&str, &str)> {
    // `/\(([A-Za-z0-9_]+)\)$/` : une parenthèse fermante au bout, des lettres
    // de mot devant elle, puis la parenthèse ouvrante.
    let inner = label.strip_suffix(')')?;
    let before = inner.trim_end_matches(is_word_char);
    let codec = &inner[before.len()..];
    if codec.is_empty() {
        return None;
    }
    let head = before.strip_suffix('(')?.trim_end_matches(is_js_whitespace);
    if head.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    Some((head, codec))
}

/// Le libellé d'une piste en titre et détail.
pub fn describe_track(label: &str, words: &TrackWords) -> TrackDescription {
    // « … - Par défaut (AC3) » : le codec que `formatTrackLabel` ajoute en fin de libellé.
    let paren = trailing_codec(js_trim(label));
    let mut parts = paren
        .map_or(label, |(head, _)| head)
        .split(" - ")
        .map(js_trim)
        .filter(|part| !part.is_empty());
    let Some(title) = parts.next() else {
        return TrackDescription {
            title: label.to_owned(),
            detail: None,
        };
    };
    // Chaque mot une fois, sans égard à la casse : le premier dit reste.
    let mut seen: Vec<String> = Vec::new();
    let mut detail: Vec<&str> = Vec::new();
    for part in parts.chain(paren.map(|(_, codec)| codec)) {
        let word = codec_name(part).or_else(|| flag_word(part, words)).unwrap_or(part);
        let key = word.to_lowercase();
        if !seen.contains(&key) {
            seen.push(key);
            detail.push(word);
        }
    }
    TrackDescription {
        title: title.to_owned(),
        detail: (!detail.is_empty()).then(|| detail.join(" · ")),
    }
}
