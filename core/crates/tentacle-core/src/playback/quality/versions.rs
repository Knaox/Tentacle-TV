//! Les VERSIONS d'un titre : plusieurs fichiers pour un même film — et, depuis
//! Jellyfin 12.0, pour un même épisode. Jellyfin les rend dans `MediaSources`,
//! la première étant celle qu'il lit par défaut.
//!
//! Portage à l'identique de `utils/mediaVersions.ts` (shared). Une seule
//! source : aucun sélecteur — `media_versions` rend une liste vide.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_collate::js_locale_compare_numeric;
use super::source::QualityMediaStream;
use crate::playback::js_number::{js_number_string, js_truthy, truthy};
use crate::text::js_trim;

/// Le paramètre de l'adresse de lecture qui porte la version choisie (`/watch/:id?version=`).
pub const VERSION_QUERY_PARAM: &str = "version";

/// Une version proposée au choix.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MediaVersion {
    /// L'identifiant de la source (`MediaSourceId`), ce que le lecteur demande.
    pub id: String,
    /// Le nom que Jellyfin tire du fichier (« 1080p », « Director's Cut »), ou la définition.
    pub label: String,
}

/// Ce que la règle lit d'une source : son identifiant, son nom, ses pistes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct MediaVersionSource {
    pub id: String,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub name: Option<String>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub media_streams: Option<Vec<QualityMediaStream>>,
}

/// `source.MediaStreams?.find((s) => s.Type === "Video")?.Height`.
fn video_height(source: &MediaVersionSource) -> Option<f64> {
    source
        .media_streams
        .as_deref()?
        .iter()
        .find(|stream| stream.is_kind("Video"))?
        .height
}

fn version_label(source: &MediaVersionSource, index: usize) -> String {
    let name = source.name.as_deref().map(js_trim).unwrap_or_default();
    if !name.is_empty() {
        return name.to_owned();
    }
    match truthy(video_height(source)) {
        Some(height) => format!("{}p", js_number_string(height)),
        None => format!("Version {}", index + 1),
    }
}

/// `/(\d{3,4})p\b/i.exec(label)?.[1]` : la première suite de 3 ou 4 chiffres
/// suivie d'un « p » en fin de mot (« 720p », pas « 720px » ni « 12345 p »).
fn definition_in_label(label: &str) -> Option<f64> {
    let bytes = label.as_bytes();
    let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
    // Fin de mot : la fin du texte, ou un caractère qui n'est ni lettre ASCII, ni chiffre, ni « _ ».
    let closes = |at: usize| {
        matches!(bytes.get(at), Some(b'p' | b'P'))
            && !bytes
                .get(at + 1)
                .is_some_and(|next| next.is_ascii_alphanumeric() || *next == b'_')
    };
    for start in 0..bytes.len() {
        if !(digit(start) && digit(start + 1) && digit(start + 2)) {
            continue;
        }
        // Gourmand : quatre chiffres d'abord, trois sinon.
        let length = if digit(start + 3) && closes(start + 4) {
            4
        } else if closes(start + 3) {
            3
        } else {
            continue;
        };
        return label.get(start..start + length)?.parse().ok();
    }
    None
}

/// La définition d'une version : celle du flux vidéo, sinon celle que dit son nom (« 720p »).
fn definition(source: &MediaVersionSource, label: &str) -> f64 {
    video_height(source).unwrap_or_else(|| definition_in_label(label).unwrap_or(0.0))
}

/// Les versions à proposer ; vide quand il n'y a rien à choisir (une source, ou
/// aucune). Dans un ordre STABLE — définition décroissante, puis nom : Jellyfin
/// met en tête la dernière version lue par le compte, et les pastilles ne
/// doivent pas changer de place d'une visite à l'autre. La version par défaut,
/// elle, reste la première de Jellyfin (`pick_media_source`).
pub fn media_versions(sources: Option<&[MediaVersionSource]>) -> Vec<MediaVersion> {
    let Some(sources) = sources.filter(|sources| sources.len() >= 2) else {
        return Vec::new();
    };
    let mut ranked: Vec<(f64, MediaVersion)> = sources
        .iter()
        .enumerate()
        .map(|(index, source)| {
            let label = version_label(source, index);
            let rank = definition(source, &label);
            let id = source.id.clone();
            (rank, MediaVersion { id, label })
        })
        .collect();
    // Tri par insertion : stable comme `Array.sort`, et sans exigence d'ordre
    // total (une différence NaN retombe sur le nom, comme `b.rank - a.rank || …`).
    for next in 1..ranked.len() {
        let mut at = next;
        while at > 0 && version_order(&ranked[at - 1], &ranked[at]) == Ordering::Greater {
            ranked.swap(at - 1, at);
            at -= 1;
        }
    }
    ranked.into_iter().map(|(_, version)| version).collect()
}

/// `b.rank - a.rank || a.label.localeCompare(b.label, undefined, { numeric: true })`.
fn version_order(a: &(f64, MediaVersion), b: &(f64, MediaVersion)) -> Ordering {
    let difference = b.0 - a.0;
    if !js_truthy(difference) {
        return js_locale_compare_numeric(&a.1.label, &b.1.label);
    }
    if difference < 0.0 {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

/// La source à lire : la version demandée si le titre l'a, sinon la première
/// (celle de Jellyfin). `id_of` dit l'identifiant d'une source.
pub fn pick_media_source<'a, T>(
    sources: Option<&'a [T]>,
    version_id: Option<&str>,
    id_of: impl Fn(&T) -> &str,
) -> Option<&'a T> {
    let sources = sources.filter(|sources| !sources.is_empty())?;
    version_id
        .filter(|id| !id.is_empty())
        .and_then(|id| sources.iter().find(|source| id_of(source) == id))
        .or(sources.first())
}
