//! Le maître HLS d'une bande-annonce YouTube, LU et RÉÉCRIT — portage de
//! `apps/backend/src/services/trailers/hlsPlaylists.ts` (`parseMaster`,
//! `startVariant`, `renderMaster`), sans le relais : en connexion directe
//! l'appareil a fait l'extraction lui-même, les adresses de YouTube sont
//! signées pour LUI et restent telles quelles. Rien que du texte : le maître ne
//! garde que le H.264 (décodé en matériel partout) jusqu'en 1080p, sans
//! sous-titres, et UNE piste audio — jamais un doublage automatique
//! (`trailer_master_audio`). Module pur ; parité :
//! `core/parity/discovery/trailerMaster.cases.json`.

use super::trailer_audio::{AudioAttrs, AudioChoice, AudioTag, audio_tag_of};
use super::trailer_master_audio::{AudioInventory, Rendition, Variant, as_default, select_master_audio};
use super::trailers::js_string_to_number;

/// La hauteur de la variante de départ : nette tout de suite, et un premier segment petit.
pub const START_HEIGHT: f64 = 720.0;
/// Au-delà, rien n'est gardé : une bande-annonce n'y gagne rien.
pub const MAX_HEIGHT: f64 = 1080.0;

const HEADER_TAGS: [&str; 2] = ["#EXT-X-VERSION:", "#EXT-X-INDEPENDENT-SEGMENTS"];

/// Une variante du maître : sa ligne `#EXT-X-STREAM-INF`, son adresse.
#[derive(Clone, Debug, PartialEq)]
pub struct MasterVariant {
    pub inf: String,
    pub upstream: String,
    pub bandwidth: f64,
    pub height: f64,
    /// Le codec vidéo déclaré (`avc1.640028`…), vide si le maître n'en dit rien.
    pub video: String,
    pub audio_group: Option<String>,
    /// La piste d'une variante MUXÉE, quand le maître la marque.
    pub audio_tag: Option<AudioTag>,
}

/// Une piste audio séparée (`#EXT-X-MEDIA:TYPE=AUDIO`).
#[derive(Clone, Debug, PartialEq)]
pub struct MasterRendition {
    pub line: String,
    pub upstream: String,
    pub group: String,
    pub tag: AudioTag,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Master {
    pub variants: Vec<MasterVariant>,
    pub audio: Vec<MasterRendition>,
    /// Les lignes d'en-tête gardées telles quelles.
    pub header: Vec<String>,
    /// La piste retenue, quand le maître en marque plusieurs ; `None` : rien à choisir.
    pub audio_choice: Option<AudioChoice>,
}

impl Rendition for MasterRendition {
    fn group(&self) -> &str {
        &self.group
    }

    fn tag(&self) -> &AudioTag {
        &self.tag
    }

    fn made_default(&self) -> Self {
        Self {
            line: as_default(&self.line),
            ..self.clone()
        }
    }
}

impl Variant for MasterVariant {
    fn audio_group(&self) -> Option<&str> {
        self.audio_group.as_deref()
    }

    fn audio_tag(&self) -> Option<&AudioTag> {
        self.audio_tag.as_ref()
    }
}

/// La valeur de l'attribut `name` d'une ligne (`[:,]NAME=("…"|[^,]*)`), guillemets ôtés.
pub fn attribute(line: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=");
    let at = line
        .match_indices(&needle)
        .find(|(at, _)| line[..*at].ends_with([':', ',']))
        .map(|(at, _)| at + needle.len())?;
    let rest = &line[at..];
    if let Some(quoted) = rest.strip_prefix('"')
        && let Some(end) = quoted.find('"')
    {
        return Some(quoted[..end].to_owned());
    }
    Some(rest.split(',').next().unwrap_or("").to_owned())
}

/// Le codec vidéo d'une liste `CODECS` : le premier qui n'est pas de l'audio.
fn video_codec(codecs: Option<&str>) -> String {
    const AUDIO: [&str; 5] = ["mp4a", "ac-3", "ec-3", "opus", "flac"];
    let Some(codecs) = codecs.filter(|codecs| !codecs.is_empty()) else {
        return String::new();
    };
    codecs
        .split(',')
        .map(crate::text::js_trim)
        .find(|codec| {
            let lower = codec.to_ascii_lowercase();
            !AUDIO.iter().any(|audio| lower.starts_with(audio))
        })
        .unwrap_or("")
        .to_owned()
}

/// `codec === "" || /^avc[13]\./i`.
fn is_h264(codec: &str) -> bool {
    let lower = codec.to_ascii_lowercase();
    codec.is_empty() || lower.starts_with("avc1.") || lower.starts_with("avc3.")
}

/// La hauteur d'une variante (`/RESOLUTION=\d+x(\d+)/`) ; 0 sans elle.
pub fn height_of(line: &str) -> f64 {
    line.match_indices("RESOLUTION=")
        .find_map(|(at, marker)| {
            let rest = &line[at + marker.len()..];
            let width = rest.bytes().take_while(u8::is_ascii_digit).count();
            let after = rest.get(width..)?.strip_prefix('x').filter(|_| width > 0)?;
            let length = after.bytes().take_while(u8::is_ascii_digit).count();
            (length > 0).then(|| js_string_to_number(&after[..length]))
        })
        .unwrap_or(0.0)
}

/// L'adresse d'une entrée du maître. YouTube les donne ABSOLUES ; une adresse
/// relative se pose derrière le dossier du maître (sans normalisation).
fn resolve(uri: &str, base: &str) -> String {
    if uri.contains("://") {
        return uri.to_owned();
    }
    let origin_end = base
        .find("://")
        .map(|at| base[at + 3..].find('/').map_or(base.len(), |slash| at + 3 + slash))
        .unwrap_or(0);
    if let Some(rest) = uri.strip_prefix("//") {
        return format!("{}//{rest}", base.split("//").next().unwrap_or("https:"));
    }
    if uri.starts_with('/') {
        return format!("{}{uri}", &base[..origin_end]);
    }
    let folder = base
        .rfind('/')
        .filter(|at| *at >= origin_end)
        .map_or(base, |at| &base[..at]);
    format!("{folder}/{uri}")
}

/// La piste d'une variante muxée, si le maître en dit quelque chose.
fn variant_audio_tag(line: &str, uri: &str) -> Option<AudioTag> {
    let content_id = attribute(line, "YT-EXT-AUDIO-CONTENT-ID");
    let xtags = attribute(line, "YT-EXT-XTAGS");
    let tag = audio_tag_of(AudioAttrs {
        xtags: xtags.as_deref(),
        uri: Some(uri),
        name: None,
        language: content_id.as_deref().and_then(|id| id.split('.').next()),
    });
    let said = tag.content != super::trailer_audio::AudioContent::Unknown || tag.lang.is_some();
    said.then_some(tag)
}

/// Retire le premier attribut `,<name>="…"` d'une ligne.
fn without_quoted(line: &str, name: &str) -> String {
    let needle = format!(",{name}=\"");
    let Some(at) = line.find(&needle) else {
        return line.to_owned();
    };
    match line[at + needle.len()..].find('"') {
        Some(end) => format!("{}{}", &line[..at], &line[at + needle.len() + end + 1..]),
        None => line.to_owned(),
    }
}

/// Lit un maître et n'en garde que le H.264 jusqu'en 1080p et UNE piste audio
/// (`parseMaster`). `None` : aucune variante jouable. `wanted` : la langue
/// visée (un doublage HUMAIN dans cette langue, sinon l'originale).
pub fn parse_master(
    text: &str,
    base: &str,
    wanted: Option<&str>,
    inventory: Option<&AudioInventory>,
) -> Option<Master> {
    let lines: Vec<&str> = text.split('\n').map(crate::text::js_trim).collect();
    if lines.first() != Some(&"#EXTM3U") || !lines.iter().any(|line| line.starts_with("#EXT-X-STREAM-INF:")) {
        return None;
    }
    let header = lines
        .iter()
        .filter(|line| HEADER_TAGS.iter().any(|tag| line.starts_with(tag)))
        .map(|line| (*line).to_owned())
        .collect();
    let mut variants = Vec::new();
    let mut audio = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        index += 1;
        if line.starts_with("#EXT-X-MEDIA:") && attribute(line, "TYPE").as_deref() == Some("AUDIO") {
            let (Some(uri), Some(group)) = (attribute(line, "URI"), attribute(line, "GROUP-ID")) else {
                continue;
            };
            if uri.is_empty() || group.is_empty() {
                continue;
            }
            let tag = audio_tag_of(AudioAttrs {
                xtags: attribute(line, "YT-EXT-XTAGS").as_deref(),
                uri: Some(&uri),
                name: attribute(line, "NAME").as_deref(),
                language: attribute(line, "LANGUAGE").as_deref(),
            });
            audio.push(MasterRendition {
                line: line.to_owned(),
                upstream: resolve(&uri, base),
                group,
                tag,
            });
        } else if line.starts_with("#EXT-X-STREAM-INF:") {
            let Some(uri) = lines.get(index).filter(|uri| !uri.is_empty() && !uri.starts_with('#')) else {
                continue;
            };
            index += 1;
            let video = video_codec(attribute(line, "CODECS").as_deref());
            let height = height_of(line);
            if !is_h264(&video) || height > MAX_HEIGHT {
                continue;
            }
            // Les sous-titres de YouTube ne sont pas gardés : l'écran n'en montre pas.
            let inf = without_quoted(&without_quoted(line, "SUBTITLES"), "CLOSED-CAPTIONS");
            variants.push(MasterVariant {
                inf,
                upstream: resolve(uri, base),
                bandwidth: attribute(line, "BANDWIDTH").map_or(0.0, |value| js_string_to_number(&value)),
                height,
                video,
                audio_group: attribute(line, "AUDIO"),
                audio_tag: variant_audio_tag(line, uri),
            });
        }
    }
    let selected = select_master_audio(&audio, &variants, wanted, inventory);
    if selected.variants.is_empty() {
        return None;
    }
    let used = |group: &str| {
        selected.variants.iter().any(|variant| {
            variant
                .audio_group
                .as_deref()
                .is_some_and(|own| !own.is_empty() && own == group)
        })
    };
    Some(Master {
        audio: selected.audio.into_iter().filter(|track| used(&track.group)).collect(),
        variants: selected.variants,
        header,
        audio_choice: selected.choice,
    })
}
