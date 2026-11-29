//! Un élément de Jellyfin (`BaseItemDto`) devient une LIGNE — le port de
//! `apps/backend/src/music/jellyfin/itemMapping.ts`. Pur.
//!
//! Relevés du banc du serveur (Jellyfin 10.11) : l'enregistrement MusicBrainz
//! est `ProviderIds.MusicBrainzRecording` ; un DSF se dit `dsd_lsbf_planar`,
//! `SampleRate` 352800 et `BitDepth` 8 — des OCTETS par seconde : la vraie
//! fréquence est huit fois plus haute, sur un bit.

use serde_json::{Value, json};

use super::normalize_id;
use crate::octave::js;
use crate::octave::keys::normalize_mbid;

const LOSSLESS: [&str; 11] = [
    "flac", "alac", "wav", "aiff", "dsd", "ape", "wavpack", "tta", "pcm", "mlp", "truehd",
];

/// Un artiste d'un crédit : l'élément MusicArtist s'il existe, son nom, son MBID.
#[derive(Clone, Debug, PartialEq)]
pub struct RowArtist {
    pub id: Option<String>,
    pub name: String,
    pub mbid: Option<String>,
}

/// Ce que le contrat lit d'un élément de musique.
#[derive(Clone, Debug, PartialEq)]
pub struct MusicRow {
    pub id: String,
    /// « track », « album » ou « artist ».
    pub kind: &'static str,
    pub name: String,
    pub album_id: Option<String>,
    pub album_name: Option<String>,
    pub artists: Vec<RowArtist>,
    pub year: Option<Value>,
    pub track_number: Option<Value>,
    pub disc_number: Option<Value>,
    pub duration_ms: Option<i64>,
    pub recording_mbid: Option<String>,
    pub release_mbid: Option<String>,
    pub release_group_mbid: Option<String>,
    pub artist_mbid: Option<String>,
    /// Le format VRAI du fichier (`MusicAudioFormat`), `None` sans flux audio.
    pub format: Option<Value>,
    pub size_bytes: Option<Value>,
    pub normalization_gain: Option<Value>,
    /// `<élément>/<étiquette>` de l'image, ou `None`.
    pub image_tag: Option<String>,
    pub child_count: Option<Value>,
    /// Le favori du compte, quand Jellyfin le dit sur l'élément (`UserData`).
    pub favorite: Option<bool>,
}

fn text<'a>(item: &'a Value, field: &str) -> Option<&'a str> {
    js::text(item.get(field))
}

/// Un nombre posé (`x ?? null`).
fn number(item: &Value, field: &str) -> Option<Value> {
    item.get(field).filter(|value| value.is_number()).cloned()
}

fn codec_name(raw: &str, container: Option<&str>) -> String {
    let codec = raw.to_lowercase();
    if codec.starts_with("dsd_") {
        return "dsd".to_owned();
    }
    if codec == "wv" {
        return "wavpack".to_owned();
    }
    if codec.starts_with("pcm_") {
        return if matches!(container, Some("aiff" | "aif")) {
            "aiff"
        } else {
            "wav"
        }
        .to_owned();
    }
    codec
}

/// Le format VRAI du fichier, tel que Jellyfin l'a sondé ; `None` sans flux audio.
pub fn format_of(source: Option<&Value>) -> Option<Value> {
    let source = source?;
    let stream = source
        .get("MediaStreams")?
        .as_array()?
        .iter()
        .find(|stream| text(stream, "Type") == Some("Audio"))?;
    let raw_codec = text(stream, "Codec").filter(|codec| !codec.is_empty())?;
    let container = text(source, "Container").map(str::to_lowercase);
    let codec = codec_name(raw_codec, container.as_deref());
    let dsd = codec == "dsd";
    // `SampleRate ? … : null` : zéro vaut absent.
    let sample_rate = number(stream, "SampleRate")
        .filter(|rate| js::truthy(Some(rate)))
        .map(|rate| {
            if dsd {
                js::number(rate.as_f64().unwrap_or(0.0) * 8.0)
            } else {
                rate
            }
        });
    Some(json!({
        "codec": codec,
        "container": container,
        "sampleRate": sample_rate,
        "bitDepth": if dsd { Some(Value::from(1)) } else { number(stream, "BitDepth") },
        "bitrate": number(stream, "BitRate").or_else(|| number(source, "Bitrate")),
        "channels": number(stream, "Channels"),
        "lossless": LOSSLESS.contains(&codec.as_str()),
    }))
}

/// Jellyfin joint parfois plusieurs identifiants par « / » (un par artiste du crédit).
fn mbids_of(raw: Option<&str>) -> Vec<Option<String>> {
    match raw.filter(|raw| !raw.is_empty()) {
        Some(raw) => raw.split('/').map(|part| normalize_mbid(&Value::from(part))).collect(),
        None => Vec::new(),
    }
}

fn artist_refs(refs: Option<&Value>, mbids: &[Option<String>]) -> Vec<RowArtist> {
    refs.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|artist| {
            text(artist, "Name")
                .filter(|name| !name.is_empty())
                .map(|name| (artist, name))
        })
        .enumerate()
        .map(|(index, (artist, name))| RowArtist {
            id: text(artist, "Id").filter(|id| !id.is_empty()).map(normalize_id),
            name: name.to_owned(),
            mbid: mbids.get(index).cloned().flatten(),
        })
        .collect()
}

/// Des tics de Jellyfin (100 ns) aux millisecondes ; `None` pour zéro ou rien.
pub fn ticks_ms(ticks: Option<&Value>) -> Option<i64> {
    let ticks = ticks
        .filter(|value| value.is_number())?
        .as_f64()
        .filter(|ticks| *ticks > 0.0)?;
    Some(js::js_round(ticks / 10_000.0) as i64)
}

fn image_of(item: &Value) -> Option<String> {
    let own = item
        .get("ImageTags")
        .and_then(|tags| text(tags, "Primary"))
        .filter(|tag| !tag.is_empty());
    if let (Some(own), Some(id)) = (own, text(item, "Id")) {
        return Some(format!("{}/{own}", normalize_id(id)));
    }
    match (
        text(item, "AlbumId").filter(|id| !id.is_empty()),
        text(item, "AlbumPrimaryImageTag").filter(|tag| !tag.is_empty()),
    ) {
        (Some(album), Some(tag)) => Some(format!("{}/{tag}", normalize_id(album))),
        _ => None,
    }
}

fn provider_id<'a>(item: &'a Value, name: &str) -> Option<&'a str> {
    item.get("ProviderIds").and_then(|ids| text(ids, name))
}

fn mbid(raw: Option<&str>) -> Option<String> {
    raw.and_then(|raw| normalize_mbid(&Value::from(raw)))
}

/// L'enregistrement MusicBrainz : `MusicBrainzRecording` (10.9+), sinon
/// `MusicBrainzTrack`, où un Jellyfin d'avant le rangeait.
pub fn recording_of(item: &Value) -> Option<String> {
    mbid(provider_id(item, "MusicBrainzRecording")).or_else(|| mbid(provider_id(item, "MusicBrainzTrack")))
}

/// `None` pour un élément qui n'est pas de la musique (dossier, playlist, vidéo).
pub fn row_from_item(item: &Value) -> Option<MusicRow> {
    let kind = match text(item, "Type")? {
        "Audio" => "track",
        "MusicAlbum" => "album",
        "MusicArtist" => "artist",
        _ => return None,
    };
    let id = normalize_id(text(item, "Id").filter(|id| !id.is_empty())?);
    let name = text(item, "Name").unwrap_or("").to_owned();
    let artist_mbids = mbids_of(provider_id(item, "MusicBrainzArtist"));
    let source = item.get("MediaSources").and_then(|sources| sources.get(0));
    let (track, album, artist) = (kind == "track", kind == "album", kind == "artist");
    let artists = if artist {
        vec![RowArtist {
            id: Some(id.clone()),
            name: name.clone(),
            mbid: mbid(provider_id(item, "MusicBrainzArtist")),
        }]
    } else {
        // `ArtistItems?.length ? ArtistItems : AlbumArtists`.
        let credited = item
            .get("ArtistItems")
            .filter(|list| list.as_array().is_some_and(|list| !list.is_empty()));
        let album_mbids = mbids_of(provider_id(item, "MusicBrainzAlbumArtist"));
        artist_refs(
            credited.or(item.get("AlbumArtists")),
            if album { &album_mbids } else { &artist_mbids },
        )
    };
    Some(MusicRow {
        kind,
        album_id: text(item, "AlbumId")
            .filter(|album| track && !album.is_empty())
            .map(normalize_id),
        album_name: if track {
            text(item, "Album").map(str::to_owned)
        } else {
            album.then(|| name.clone())
        },
        year: number(item, "ProductionYear"),
        track_number: number(item, "IndexNumber").filter(|_| track),
        disc_number: number(item, "ParentIndexNumber").filter(|_| track),
        duration_ms: ticks_ms(item.get("RunTimeTicks")),
        recording_mbid: recording_of(item).filter(|_| track),
        release_mbid: mbid(provider_id(item, "MusicBrainzAlbum")).filter(|_| !artist),
        release_group_mbid: mbid(provider_id(item, "MusicBrainzReleaseGroup")).filter(|_| !artist),
        artist_mbid: if artist {
            mbid(provider_id(item, "MusicBrainzArtist"))
        } else {
            artist_mbids.first().cloned().flatten()
        },
        format: format_of(source).filter(|_| track),
        size_bytes: source.and_then(|source| number(source, "Size")).filter(|_| track),
        normalization_gain: number(item, "NormalizationGain"),
        image_tag: image_of(item),
        child_count: number(item, "ChildCount").filter(|_| album),
        favorite: item
            .get("UserData")
            .and_then(|data| data.get("IsFavorite"))
            .and_then(Value::as_bool),
        artists,
        name,
        id,
    })
}
