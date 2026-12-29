//! Ce que l'import d'une sortie DÉCIDE, sans réseau (`releaseModel.ts`, `musicReleases.ts`, `releaseOrder.ts`) : quels
//! fichiers partent, quel lien se reconnaît, où en est l'import, dans quel ordre ses titres entrent dans une playlist.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Au plus par lot ; au-delà, le serveur refuse (`tooMany`).
pub const FILES_PER_JOB: usize = 100;
/// Une image jointe au lot devient la pochette ; plus grande, elle ne part pas.
pub const COVER_MAX_BYTES: u64 = 25 * 1024 * 1024;

const AUDIO: [&str; 11] = [
    "mp3", "m4a", "aac", "flac", "ogg", "oga", "opus", "wav", "aif", "aiff", "zip",
];
const COVERS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];
const COVER_TYPES: [&str; 3] = ["image/jpeg", "image/png", "image/webp"];
const ARCHIVE_TYPES: [&str; 3] = ["application/zip", "application/x-zip-compressed", "application/x-zip"];
/// Les refus que l'app sait dire ; un autre se lit `failed`.
const REFUSALS: [&str; 12] = [
    "unsupported",
    "notFound",
    "unavailable",
    "budget",
    "forbidden",
    "tooLarge",
    "quota",
    "tooMany",
    "unsupportedFormat",
    "unreadable",
    "expired",
    "failed",
];

/// Un fichier de l'appareil : son adresse (`file://…`), que le moteur lit lui-même, tranche après tranche.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseFile")]
pub struct LocalFile {
    pub uri: String,
    pub name: String,
    #[ts(type = "number")]
    pub size: u64,
    /// Le type que l'appareil en dit, ou « ».
    #[serde(default, rename = "type")]
    pub mime: String,
}

/// Un choix de fichiers, trié.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseLot")]
pub struct Lot {
    /// Ce qui part : l'audio et les archives d'abord, puis les images de pochette.
    pub files: Vec<LocalFile>,
    /// Laissés de côté : ni audio, ni pochette.
    pub ignored: usize,
    /// La borne d'un lot en a coupé ; elle est dans `max`.
    pub truncated: bool,
    pub covers: usize,
    pub max: usize,
    /// La place de tout le lot, écrite.
    pub size: String,
}

/// Un lien de sortie reconnu, sans réseau.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseLink")]
pub struct ReleaseLink {
    /// `album` ou `track`.
    pub kind: String,
    /// Le lien canonique, celui qui part.
    pub url: String,
}

pub fn read_refusal(value: Option<&Value>) -> String {
    let told = value.and_then(Value::as_str);
    let known = REFUSALS.iter().find(|refusal| Some(**refusal) == told);
    (*known.unwrap_or(&"failed")).to_owned()
}

/// « 48 Mo », « 3.4 Mo » : la place d'un fichier, au dixième sous dix.
pub fn size_label(bytes: u64, lang: &str) -> String {
    let units = if lang.starts_with("en") {
        ["B", "KB", "MB", "GB"]
    } else {
        ["o", "Ko", "Mo", "Go"]
    };
    #[allow(clippy::cast_precision_loss)]
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let digits = usize::from(value < 10.0 && unit > 0);
    format!("{value:.digits$} {}", units[unit])
}

fn extension(name: &str) -> String {
    let found = name.rsplit_once('.').map(|(_, end)| end.to_ascii_lowercase());
    found.unwrap_or_default()
}

/// Une archive ZIP (le téléchargement d'un achat) : elle part telle quelle, le serveur l'ouvre.
fn archive(name: &str, mime: &str) -> bool {
    ARCHIVE_TYPES.contains(&mime) || extension(name) == "zip"
}

/// Ce qui porte des titres : de l'audio, ou une archive.
fn carries_tracks(file: &LocalFile) -> bool {
    file.mime.starts_with("audio/")
        || AUDIO.contains(&extension(&file.name).as_str())
        || archive(&file.name, &file.mime)
}

fn cover(file: &LocalFile) -> bool {
    let image = COVER_TYPES.contains(&file.mime.as_str()) || COVERS.contains(&extension(&file.name).as_str());
    image && file.size <= COVER_MAX_BYTES
}

/// Le tri d'un choix de fichiers : une image ne prend jamais la place d'un titre.
pub fn pick_lot(all: Vec<LocalFile>, lang: &str) -> Lot {
    let count = all.len();
    let (audio, others): (Vec<_>, Vec<_>) = all.into_iter().partition(carries_tracks);
    let tracks = audio.len();
    let mut files = audio;
    files.extend(others.into_iter().filter(cover));
    let kept = files.len();
    files.truncate(FILES_PER_JOB);
    Lot {
        ignored: count - kept,
        truncated: kept > FILES_PER_JOB,
        covers: files.len().saturating_sub(tracks),
        max: FILES_PER_JOB,
        size: size_label(files.iter().map(|file| file.size).sum(), lang),
        files,
    }
}

fn bandcamp(raw: &str) -> Option<ReleaseLink> {
    let (_, rest) = raw.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let host = host.split(':').next()?.to_ascii_lowercase();
    if host != "bandcamp.com" && !host.ends_with(".bandcamp.com") {
        return None;
    }
    let path = tail.split(['?', '#']).next()?;
    let path = path.strip_suffix('/').unwrap_or(path);
    let (kind, slug) = path.strip_prefix('/')?.split_once('/')?;
    let kind = kind.to_ascii_lowercase();
    let safe = (1..=200).contains(&slug.len())
        && !slug.starts_with('-')
        && slug.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    if !matches!(kind.as_str(), "album" | "track") || !safe {
        return None;
    }
    Some(ReleaseLink {
        url: format!("https://{host}/{kind}/{slug}"),
        kind,
    })
}

/// Le premier lien Bandcamp d'un texte (« Écoutez … https://x.bandcamp.com/album/y?from=… »).
pub fn recognize_link(text: &str) -> Option<ReleaseLink> {
    text.split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\''))
        .filter_map(|word| {
            let lower = word.to_ascii_lowercase();
            let at = lower.find("https://").or_else(|| lower.find("http://"))?;
            word.get(at..)
        })
        .find_map(bandcamp)
}

fn files_of(job: &Value) -> impl Iterator<Item = &Value> {
    job["files"].as_array().into_iter().flatten()
}

pub fn count_of(job: &Value, state: &str) -> usize {
    files_of(job).filter(|file| file["state"] == state).count()
}

/// De 0 à 1 : l'envoi pèse 90 %, la lecture le reste ; jamais 1 avant la fin.
pub fn fraction(job: Option<&Value>, sent: u64, total: u64) -> f64 {
    let Some(job) = job else { return 0.02 };
    let reading = job["state"] == "reading";
    if job["state"] == "done" || job["state"] == "failed" {
        return 1.0;
    }
    if total == 0 {
        return if reading { 0.5 } else { 0.05 };
    }
    #[allow(clippy::cast_precision_loss)]
    let share = sent.min(total) as f64 / total as f64;
    (share * 0.9 + if reading { 0.05 } else { 0.0 }).min(0.98)
}

/// L'album où mener à la fin : celui que le serveur désigne, sinon le premier créé.
pub fn arrival(job: &Value) -> Option<&Value> {
    let albums = job["albums"].as_array()?;
    let focus = job["focus"]["albumId"].as_str();
    let aimed = albums
        .iter()
        .find(|album| focus.is_some() && album["external"]["id"].as_str() == focus);
    aimed.or_else(|| albums.first())
}

/// Les titres d'un import de fichiers, dans l'ordre où ils entrent dans une playlist : album par album (disque, puis piste),
/// puis ceux qu'aucun album relu ne porte. Un album venu d'une ARCHIVE entre en entier ; un autre, pour les titres de CE lot
/// seulement (complété, il garde ses anciens titres hors de la playlist).
pub fn playlist_order(job: &Value, albums: &[Option<Value>]) -> Vec<String> {
    let mut from_files: Vec<&str> = Vec::new();
    for file in files_of(job).filter(|file| file["state"] == "read" || file["state"] == "duplicate") {
        if let Some(id) = file["trackId"]
            .as_str()
            .filter(|id| !id.is_empty() && !from_files.contains(id))
        {
            from_files.push(id);
        }
    }
    let whole =
        files_of(job).any(|file| file["state"] == "read" && archive(file["name"].as_str().unwrap_or_default(), ""));
    let mut order: Vec<String> = Vec::new();
    let tracks = albums.iter().flatten().filter_map(|album| album["tracks"].as_array());
    for id in tracks.flatten().filter_map(|track| track["external"]["id"].as_str()) {
        if (whole || from_files.contains(&id)) && !order.iter().any(|known| known == id) {
            order.push(id.to_owned());
        }
    }
    for id in from_files {
        if !order.iter().any(|known| known == id) {
            order.push(id.to_owned());
        }
    }
    order
}
