//! Les pistes audio d'une vidéo YouTube : l'ORIGINALE, les doublages humains,
//! et les doublages AUTOMATIQUES (voix de synthèse, traduction par IA) —
//! portage à l'identique de `apps/backend/src/services/trailers/audioTracks.ts`.
//! YouTube les marque dans ses « xtags » (`acont=original|dubbed|dubbed-auto|
//! descriptive`, `lang`) : sur chaque `#EXT-X-MEDIA` audio d'un maître HLS
//! (`YT-EXT-XTAGS`, protobuf en base64 ; le NAME ; l'URI) et dans l'adresse des
//! formats. Toutes y sont `AUTOSELECT=YES` : un lecteur prendrait celle de la
//! langue de l'APPAREIL — le doublage par IA.
//!
//! La règle : un doublage automatique n'est JAMAIS joué. On garde un doublage
//! humain dans la langue visée, sinon l'originale. Module pur ; parité :
//! `core/parity/discovery/trailerAudio*.cases.json`.

use serde::{Deserialize, Serialize};

use crate::text::js_trim;

/// Le contenu d'une piste, d'après YouTube ; `Unknown` : rien ne le dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioContent {
    #[serde(rename = "original")]
    Original,
    #[serde(rename = "dubbed")]
    Dubbed,
    #[serde(rename = "dubbed-auto")]
    DubbedAuto,
    #[serde(rename = "descriptive")]
    Descriptive,
    #[serde(rename = "unknown")]
    Unknown,
}

/// Ce qu'une piste dit d'elle : son contenu, et sa langue si quelque chose la dit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioTag {
    pub content: AudioContent,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// La piste à jouer : `Original` ou `Dubbed`, et sa langue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioChoice {
    pub content: AudioContent,
    pub lang: String,
}

/// La langue principale (`fr-FR` → `fr`).
pub fn primary_lang(lang: Option<&str>) -> String {
    lang.unwrap_or("").split('-').next().unwrap_or("").to_lowercase()
}

fn content_of(value: Option<&str>) -> AudioContent {
    let value = value.unwrap_or("").to_lowercase();
    match value.as_str() {
        "original" => AudioContent::Original,
        "dubbed" => AudioContent::Dubbed,
        "dubbed-auto" => AudioContent::DubbedAuto,
        "descriptive" => AudioContent::Descriptive,
        other if other.starts_with("dubbed-auto") => AudioContent::DubbedAuto,
        _ => AudioContent::Unknown,
    }
}

/// `Buffer.from(texte, "base64")` : indulgent — l'alphabet d'adresse (`-`, `_`)
/// accepté, tout autre caractère passé, la lecture arrêtée au remplissage.
fn base64_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0_u32, 0_u32);
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            _ => continue,
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    out
}

/// Lit un varint protobuf à `at` : sa valeur et l'indice qui le suit ; `None` s'il déborde.
fn varint(bytes: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut value = 0_usize;
    let mut shift = 0;
    let mut index = at;
    while index < bytes.len() && shift < 28 {
        value |= usize::from(bytes[index] & 0x7f) << shift;
        if bytes[index] & 0x80 == 0 {
            return Some((value, index + 1));
        }
        index += 1;
        shift += 7;
    }
    None
}

/// Les champs « chaîne » (type 2) d'un message protobuf, dans l'ordre : numéro, octets.
fn fields(bytes: &[u8]) -> Vec<(usize, &[u8])> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let Some((key, after_key)) = varint(bytes, at).filter(|(key, _)| key & 7 == 2) else {
            return out;
        };
        let Some((length, start)) = varint(bytes, after_key).filter(|(length, start)| start + length <= bytes.len())
        else {
            return out;
        };
        out.push((key >> 3, &bytes[start..start + length]));
        at = start + length;
    }
    out
}

/// Des paires clé → valeur, dans l'ordre d'arrivée ; la dernière d'une clé l'emporte.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Xtags(Vec<(String, String)>);

impl Xtags {
    fn set(&mut self, key: String, value: String) {
        match self.0.iter_mut().find(|(known, _)| *known == key) {
            Some(entry) => entry.1 = value,
            None => self.0.push((key, value)),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, value)| value.as_str())
    }

    pub fn pairs(&self) -> &[(String, String)] {
        &self.0
    }
}

/// `YT-EXT-XTAGS` (protobuf en base64 : des paires `{1: clé, 2: valeur}`) ; illisible : rien.
pub fn decode_xtags(base64: &str) -> Xtags {
    let mut out = Xtags::default();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let bytes = base64_bytes(base64);
    for (number, pair) in fields(&bytes) {
        if number != 1 {
            continue;
        }
        // `new Map(champs)` : le dernier champ d'un numéro l'emporte.
        let parts = fields(pair);
        let last = |wanted| parts.iter().rev().find(|(n, _)| *n == wanted).map(|(_, bytes)| *bytes);
        // Comme la source : une clé ou une valeur VIDE compte (un tableau d'octets vide est « vrai »).
        if let (Some(key), Some(value)) = (last(1), last(2)) {
            out.set(text(key), text(value));
        }
    }
    out
}

/// `decodeURIComponent` : `None` là où JavaScript lèverait (suite `%` mal formée, octets illisibles).
fn decode_uri_component(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = text.get(at + 1..at + 3)?;
            out.push(
                u8::from_str_radix(hex, 16)
                    .ok()
                    .filter(|_| hex.bytes().all(|b| b.is_ascii_hexdigit()))?,
            );
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// `/%[0-9a-f]{2}/i.test(texte)`.
fn has_escape(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes
        .windows(3)
        .any(|window| window[0] == b'%' && window[1].is_ascii_hexdigit() && window[2].is_ascii_hexdigit())
}

/// Les xtags écrits en clair dans une adresse (`xtags=acont%3Ddubbed-auto%3Alang%3Dfr-FR`,
/// ou `xtags%3D…` dans un chemin).
pub fn url_xtags(url: &str) -> Xtags {
    let mut out = Xtags::default();
    let lower = url.to_ascii_lowercase();
    let raw = lower.match_indices("xtags").find_map(|(at, word)| {
        let rest = &lower[at + word.len()..];
        // « xtags=… » dans une requête, « xtags%3D… » dans un chemin.
        let skipped = if rest.starts_with('=') {
            1
        } else {
            rest.starts_with("%3d").then_some(3)?
        };
        let start = at + word.len() + skipped;
        let end = url[start..].find(['&', '/']).map_or(url.len(), |end| start + end);
        Some(&url[start..end])
    });
    let Some(raw) = raw.filter(|raw| !raw.is_empty()) else {
        return out;
    };
    let mut text = raw.to_owned();
    for _ in 0..3 {
        if !has_escape(&text) {
            break;
        }
        match decode_uri_component(&text) {
            Some(decoded) => text = decoded,
            None => break,
        }
    }
    for part in text.split([':', ';']) {
        let mut sides = part.split('=');
        if let (Some(key), Some(value)) = (sides.next(), sides.next())
            && !key.is_empty()
            && !value.is_empty()
        {
            out.set(js_trim(key).to_owned(), js_trim(value).to_owned());
        }
    }
    out
}

/// Ce qu'on sait d'une piste : ses xtags, son adresse, son nom, sa langue déclarée.
#[derive(Clone, Copy, Debug, Default)]
pub struct AudioAttrs<'a> {
    pub xtags: Option<&'a str>,
    pub uri: Option<&'a str>,
    pub name: Option<&'a str>,
    pub language: Option<&'a str>,
}

/// Ce qu'une piste dit d'elle (`audioTagOf`) : les xtags d'abord, puis l'adresse,
/// puis le NAME (« … - dubbed-auto »).
pub fn audio_tag_of(attrs: AudioAttrs<'_>) -> AudioTag {
    let mut tags = attrs
        .uri
        .filter(|uri| !uri.is_empty())
        .map(url_xtags)
        .unwrap_or_default();
    if let Some(xtags) = attrs.xtags.filter(|xtags| !xtags.is_empty()) {
        for (key, value) in decode_xtags(xtags).pairs() {
            tags.set(key.clone(), value.clone());
        }
    }
    let mut content = content_of(tags.get("acont"));
    let name = attrs.name.unwrap_or("").to_ascii_lowercase();
    if content == AudioContent::Unknown && (name.contains("dubbed-auto") || name.contains("auto-dubbed")) {
        content = AudioContent::DubbedAuto;
    }
    let lang = tags
        .get("lang")
        .filter(|lang| !lang.is_empty())
        .or(attrs.language.filter(|lang| !lang.is_empty()));
    AudioTag {
        content,
        lang: lang.map(str::to_owned),
    }
}

/// Une piste qu'aucun lecteur ne doit jouer : doublage automatique, ou audiodescription.
pub fn is_unplayable_audio(tag: &AudioTag) -> bool {
    matches!(tag.content, AudioContent::DubbedAuto | AudioContent::Descriptive)
}

/// La piste à jouer parmi celles qu'on connaît (`chooseAudio`) : un doublage
/// HUMAIN dans la langue `wanted`, sinon l'originale. `None` : aucune piste
/// marquée jouable (la vidéo n'a qu'une piste, ou YouTube ne dit rien).
pub fn choose_audio(tags: &[AudioTag], wanted: Option<&str>) -> Option<AudioChoice> {
    let wanted = primary_lang(wanted);
    let with_lang = |content| {
        move |tag: &&AudioTag| tag.content == content && tag.lang.as_deref().is_some_and(|lang| !lang.is_empty())
    };
    let human = tags
        .iter()
        .filter(with_lang(AudioContent::Dubbed))
        .find(|tag| !wanted.is_empty() && primary_lang(tag.lang.as_deref()) == wanted);
    let pick = human.or_else(|| tags.iter().find(with_lang(AudioContent::Original)))?;
    Some(AudioChoice {
        content: pick.content,
        lang: pick.lang.clone()?,
    })
}
