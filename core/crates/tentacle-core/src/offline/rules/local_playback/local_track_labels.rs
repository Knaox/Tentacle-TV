//! Libellés lisibles des pistes d'un fichier LOCAL.
//!
//! Portage à l'identique de `playback/localTrackLabels.ts` (offline-core). En
//! ligne, Jellyfin fournit un `DisplayTitle` déjà présentable ; hors ligne il
//! n'y a que la liste de pistes du lecteur natif, dont les champs sont bruts.
//! Ce module en fait « Français (Belgique) », « Anglais », « Français — Forced ».
//!
//! La sortie suit la convention « Nom - CODEC » (le sélecteur de pistes en
//! extrait le badge de codec) ; les mentions Forced/SDH sont séparées par un
//! tiret CADRATIN, qui ne collide pas avec le « - » de découpe.
//!
//! Le repli `Intl.DisplayNames` des moteurs qui l'ont (V8, JavaScriptCore),
//! pour une langue absente de la table, n'est pas d'ici : comme sous Hermes,
//! le code brut en majuscules.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::lang_names::language_display_name;
use super::words::{boundary, canonical, is_separator, literal_at};
use crate::text::{is_js_whitespace, js_trim};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, optional_fields = nullable)]
pub struct OfflineLocalTrackInput {
    pub lang: Option<String>,
    pub title: Option<String>,
    pub codec: Option<String>,
    pub forced: Option<bool>,
    /// Malentendants — déduit du nom de side-car, mpv ne l'expose pas.
    pub sdh: Option<bool>,
}

/// `[a-z0-9_à-öø-ÿ]` sans égard à la casse : ce qui prolongerait le mot « forcé ».
fn continues_word(c: char) -> bool {
    let members = ('a'..='z')
        .chain('0'..='9')
        .chain(['_'])
        .chain('à'..='ö')
        .chain('ø'..='ÿ');
    members.into_iter().any(|member| canonical(member) == canonical(c))
}

/// `\bforc(ed|é|ee|ée)s?(?![a-z0-9_à-öø-ÿ])` : la première occurrence, de… à.
fn find_forced(chars: &[char]) -> Option<(usize, usize)> {
    (0..chars.len()).find_map(|start| {
        let stem = literal_at(chars, start, "forc").filter(|_| boundary(chars, start))?;
        ["ed", "é", "ee", "ée"].iter().find_map(|ending| {
            let end = literal_at(chars, stem, ending)?;
            let free = |at: usize| !chars.get(at).is_some_and(|next| continues_word(*next));
            let plural = literal_at(chars, end, "s").filter(|plural| free(*plural));
            plural.or_else(|| free(end).then_some(end)).map(|end| (start, end))
        })
    })
}

/// `\b(sdh|cc|hearing[- ]impaired|malentendants?)\b` : la première occurrence.
fn find_sdh(chars: &[char]) -> Option<(usize, usize)> {
    let whole = |end: usize| boundary(chars, end).then_some(end);
    (0..chars.len()).find_map(|start| {
        if !boundary(chars, start) {
            return None;
        }
        let hearing = || {
            let gap = literal_at(chars, start, "hearing")?;
            let after = literal_at(chars, gap, "-").or_else(|| literal_at(chars, gap, " "))?;
            literal_at(chars, after, "impaired").and_then(whole)
        };
        let impaired = || {
            let end = literal_at(chars, start, "malentendant")?;
            literal_at(chars, end, "s").and_then(whole).or_else(|| whole(end))
        };
        let end = literal_at(chars, start, "sdh")
            .and_then(whole)
            .or_else(|| literal_at(chars, start, "cc").and_then(whole))
            .or_else(hearing)
            .or_else(impaired)?;
        Some((start, end))
    })
}

fn without(chars: &[char], range: Option<(usize, usize)>) -> Vec<char> {
    match range {
        Some((start, end)) => chars[..start].iter().chain(&chars[end..]).copied().collect(),
        None => chars.to_vec(),
    }
}

/// Le titre débarrassé de ses drapeaux, de ses crochets et de ses séparateurs de bord.
fn meaningful_title(title: &str) -> String {
    let chars: Vec<char> = title.chars().collect();
    let chars = without(&chars, find_forced(&chars));
    let chars = without(&chars, find_sdh(&chars));
    // Crochets et parenthèses retirés, puis toute suite de DEUX blancs ou plus ramenée à une espace.
    let mut text = String::new();
    let mut blanks: Vec<char> = Vec::new();
    let flush = |text: &mut String, blanks: &mut Vec<char>| {
        match blanks.as_slice() {
            [] => {}
            [single] => text.push(*single),
            _ => text.push(' '),
        }
        blanks.clear();
    };
    for c in chars.into_iter().filter(|c| !matches!(c, '[' | ']' | '(' | ')')) {
        if is_js_whitespace(c) {
            blanks.push(c);
        } else {
            flush(&mut text, &mut blanks);
            text.push(c);
        }
    }
    flush(&mut text, &mut blanks);
    js_trim(text.trim_start_matches(is_separator).trim_end_matches(is_separator)).to_owned()
}

/// Codecs aux noms d'affichage établis ; sinon la valeur brute si elle a l'air d'un sigle.
fn codec_label(codec: Option<&str>) -> Option<String> {
    let codec = codec.filter(|codec| !codec.is_empty())?;
    let known = match codec.to_lowercase().as_str() {
        "subrip" | "srt" => "SRT",
        "ass" => "ASS",
        "ssa" => "SSA",
        "webvtt" | "vtt" => "VTT",
        "mov_text" => "TX3G",
        "eac3" => "EAC3",
        "ac3" => "AC3",
        "aac" => "AAC",
        "dts" => "DTS",
        "truehd" => "TrueHD",
        "flac" => "FLAC",
        "opus" => "Opus",
        "mp3" => "MP3",
        "vorbis" => "Vorbis",
        "pcm_s16le" => "PCM",
        "pgs" | "hdmv_pgs_subtitle" => "PGS",
        "dvd_subtitle" => "VobSub",
        _ => "",
    };
    if !known.is_empty() {
        return Some(known.to_owned());
    }
    let acronym = (2..=8).contains(&codec.len()) && codec.bytes().all(|byte| byte.is_ascii_alphanumeric());
    acronym.then(|| codec.to_ascii_uppercase())
}

/// « fr-BE » → « Français (Belgique) » : la table, sinon le code brut en majuscules.
fn language_label(lang: Option<&str>, locale: &str) -> Option<String> {
    let raw = lang
        .map(js_trim)
        .filter(|raw| !raw.is_empty() && raw.to_lowercase() != "und")?;
    Some(language_display_name(Some(raw), locale).map_or_else(|| raw.to_uppercase(), str::to_owned))
}

/// Libellé d'une piste locale. `fallback` sert quand ni langue ni titre
/// exploitable n'existent (typiquement `player:trackFallback`).
pub fn format_local_track_label(track: &OfflineLocalTrackInput, locale: &str, fallback: &str) -> String {
    let title = track.title.as_deref().map_or("", js_trim);
    let chars: Vec<char> = title.chars().collect();
    let is_forced = track.forced == Some(true) || find_forced(&chars).is_some();
    let is_sdh = track.sdh == Some(true) || find_sdh(&chars).is_some();
    // Un titre qui ne fait que répéter un drapeau (« Forced », « SDH »)
    // n'apporte rien : la mention est déjà rendue à part.
    let meaningful = meaningful_title(title);
    let language = language_label(track.lang.as_deref(), locale);
    // Le titre l'emporte quand il est informatif (« Commentaire du
    // réalisateur ») et n'est pas une simple redite du nom de langue.
    let same_as_language = language
        .as_ref()
        .is_some_and(|language| meaningful.to_lowercase() == language.to_lowercase());
    let base = match (&language, !meaningful.is_empty() && !same_as_language) {
        (Some(language), true) => Some(format!("{language} — {meaningful}")),
        (None, true) => Some(meaningful),
        (language, false) => language.clone(),
    };
    let mut name = base.unwrap_or_else(|| fallback.to_owned());
    for flag in [is_forced.then_some("Forced"), is_sdh.then_some("SDH")]
        .into_iter()
        .flatten()
    {
        name = format!("{name} — {flag}");
    }
    match codec_label(track.codec.as_deref()) {
        Some(codec) => format!("{name} - {codec}"),
        None => name,
    }
}
