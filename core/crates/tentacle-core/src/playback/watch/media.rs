//! Ce que le lecteur MONTRE d'un titre : titres, pistes (libellé, langue,
//! adresse d'un sous-titre), affiche du chargement, carte d'un épisode voisin.
//!
//! Portage de `watchSessionMedia.ts` (l'ancien web, gelé). Les adresses sont
//! fabriquées ici (`MediaAddressing`), jamais par l'écran.

use crate::playback::tracks::native::{is_bitmap_subtitle, native_sub_format};
use crate::playback::tracks::{TrackLine, track_line};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::title_logo_address;
use crate::library::detail::images::resolve_logo_image;
use crate::playback::address::{MediaAddressing, MediaImageRequest};
use crate::playback::tracking::{EpisodeCodeStyle, format_episode_code};

const TICKS_PER_SECOND: f64 = 10_000_000.0;
/// La description d'une carte d'épisode : 120 caractères au plus.
const CARD_DESCRIPTION_MAX: usize = 120;

/// Une piste du titre, prête à afficher.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackWatchTrack")]
pub struct WatchTrack {
    /// L'index du flux chez Jellyfin.
    pub index: f64,
    /// `null` : rien à dire — l'écran écrit « Piste N » (`player:trackFallback`).
    pub label: Option<String>,
    /// La ligne du panneau du bureau : le nom, puis la langue et le codec (`trackLabel.ts`).
    #[ts(optional = nullable)]
    pub line: Option<TrackLine>,
    pub language: Option<String>,
    pub codec: Option<String>,
    /// Un fichier à part chez Jellyfin (hors du conteneur).
    pub external: bool,
    pub forced: bool,
    pub default: bool,
    /// Sous-titre : son adresse (WebVTT), fabriquée par le moteur.
    pub url: Option<String>,
    /// Sous-titre TEXTE : son adresse au format que le lecteur natif rend (`ass`, `srt`) ;
    /// `null` pour une image (PGS…), que Jellyfin ne sait pas rendre en texte.
    pub native_url: Option<String>,
}

/// La carte d'un épisode voisin (« Épisode suivant », affiche de fin).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackWatchEpisode")]
pub struct WatchEpisode {
    pub item_id: String,
    /// « S01E02 — Nom ».
    pub title: String,
    pub image_url: Option<String>,
    pub description: Option<String>,
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

fn number(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_f64)
}

/// `formatTrackLabel` sans son repli traduit : « Titre - CODEC ».
pub fn track_label(stream: &Value) -> Option<String> {
    let title = text(stream, "DisplayTitle")
        .or_else(|| text(stream, "Title"))
        .or_else(|| text(stream, "Language"))?;
    let codec = text(stream, "Codec").map(str::to_uppercase);
    Some(match codec {
        Some(codec) if !title.to_uppercase().contains(&codec) => format!("{title} - {codec}"),
        _ => title.to_owned(),
    })
}

fn of_type<'a>(streams: &'a [Value], kind: &'a str) -> impl Iterator<Item = &'a Value> {
    streams.iter().filter(move |stream| text(stream, "Type") == Some(kind))
}

fn track(stream: &Value, url: Option<String>, native_url: Option<String>) -> WatchTrack {
    let flag = |key: &str| stream.get(key).and_then(Value::as_bool).unwrap_or(false);
    WatchTrack {
        index: number(stream, "Index").unwrap_or(0.0),
        label: track_label(stream),
        line: track_line(track_label(stream).as_deref()),
        language: text(stream, "Language").map(str::to_lowercase),
        codec: text(stream, "Codec").map(str::to_lowercase),
        external: flag("IsExternal"),
        forced: flag("IsForced"),
        default: flag("IsDefault"),
        url,
        native_url,
    }
}

pub fn audio_tracks(streams: &[Value]) -> Vec<WatchTrack> {
    of_type(streams, "Audio")
        .map(|stream| track(stream, None, None))
        .collect()
}

pub fn subtitle_tracks(
    streams: &[Value],
    addressing: &MediaAddressing,
    item_id: &str,
    media_source_id: &str,
) -> Vec<WatchTrack> {
    of_type(streams, "Subtitle")
        .map(|stream| {
            let index = number(stream, "Index").unwrap_or(0.0);
            let codec = text(stream, "Codec");
            let native = (!is_bitmap_subtitle(codec)).then(|| {
                let format = native_sub_format(codec).as_str();
                addressing.subtitle_url(item_id, media_source_id, index, format)
            });
            track(
                stream,
                Some(addressing.subtitle_url(item_id, media_source_id, index, "vtt")),
                native,
            )
        })
        .collect()
}

/// Le titre et la ligne d'épisode (`playbackTitles`).
pub fn playback_titles(item: &Value) -> (String, Option<String>) {
    let name = text(item, "Name").unwrap_or("").to_owned();
    if text(item, "Type") != Some("Episode") {
        return (name, None);
    }
    let title = text(item, "SeriesName").map_or_else(|| name.clone(), str::to_owned);
    (title, Some(format!("{} — {name}", episode_code(item))))
}

/// « S01E02 » — le code d'un épisode.
pub(super) fn episode_code(item: &Value) -> String {
    format_episode_code(
        number(item, "ParentIndexNumber"),
        number(item, "IndexNumber"),
        EpisodeCodeStyle::Padded,
    )
}

/// Où reprendre (`resumeStartSeconds`, sans copie locale) : la position de
/// Jellyfin, s'il y en a une.
pub fn resume_start_seconds(item: &Value) -> Option<f64> {
    let ticks = item
        .pointer("/UserData/PlaybackPositionTicks")
        .and_then(Value::as_f64)?;
    (ticks > 0.0).then_some(ticks / TICKS_PER_SECOND)
}

fn has_tags(item: &Value, key: &str) -> bool {
    item.get(key)
        .and_then(Value::as_array)
        .is_some_and(|tags| !tags.is_empty())
}

fn image(addressing: &MediaAddressing, item_id: &str, kind: &str, width: f64, quality: f64) -> Option<String> {
    let request = MediaImageRequest {
        width: Some(width),
        quality: Some(quality),
        ..MediaImageRequest::default()
    };
    addressing.image_url(item_id, kind, &request)
}

/// La vignette d'un épisode dans une liste (240 px) ; rien sans image.
pub(super) fn thumb_url(addressing: &MediaAddressing, item: &Value) -> Option<String> {
    let id = text(item, "Id")?;
    item.pointer("/ImageTags/Primary")?;
    image(addressing, id, "Primary", 240.0, 80.0)
}

/// Le fond du chargement (`buildPosterUrl`) : le titre, son parent, sa série.
pub fn poster_url(addressing: &MediaAddressing, item: &Value) -> Option<String> {
    let id = text(item, "Id")?;
    if has_tags(item, "BackdropImageTags") {
        return image(addressing, id, "Backdrop", 1920.0, 80.0);
    }
    if has_tags(item, "ParentBackdropImageTags")
        && let Some(parent) = text(item, "ParentBackdropItemId")
    {
        return image(addressing, parent, "Backdrop", 1920.0, 80.0);
    }
    text(item, "SeriesId").and_then(|series| image(addressing, series, "Backdrop", 1920.0, 80.0))
}

/// Le logo du titre — le sien, sinon celui de sa série (`resolve_logo_image`, la règle de la fiche) —, à l'adresse
/// EXACTE de la fiche et des cartes : la même image, déjà là quand on vient de l'une d'elles. Sans la clé que portent
/// les flux en direct (Jellyfin sert ses images sans jeton) : avec elle, c'était un autre fichier à attendre (24/12).
pub fn logo_url(addressing: &MediaAddressing, item: &Value) -> Option<String> {
    let media: MediaItem = serde_json::from_value(item.clone()).ok()?;
    let logo = resolve_logo_image(&media)?;
    Some(title_logo_address(addressing.base_url(), &logo))
}

/// La carte d'un épisode voisin (« Épisode suivant », affiche de fin).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackWatchEpisode")]
pub struct WatchEpisode {
    pub item_id: String,
    /// « S01E02 — Nom ».
    pub title: String,
    pub image_url: Option<String>,
    pub description: Option<String>,
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

fn number(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_f64)
}

/// `formatTrackLabel` sans son repli traduit : « Titre - CODEC ».
pub fn track_label(stream: &Value) -> Option<String> {
    let title = text(stream, "DisplayTitle")
        .or_else(|| text(stream, "Title"))
        .or_else(|| text(stream, "Language"))?;
    let codec = text(stream, "Codec").map(str::to_uppercase);
    Some(match codec {
        Some(codec) if !title.to_uppercase().contains(&codec) => format!("{title} - {codec}"),
        _ => title.to_owned(),
    })
}

fn of_type<'a>(streams: &'a [Value], kind: &'a str) -> impl Iterator<Item = &'a Value> {
    streams.iter().filter(move |stream| text(stream, "Type") == Some(kind))
}

fn track(stream: &Value, url: Option<String>, native_url: Option<String>) -> WatchTrack {
    let flag = |key: &str| stream.get(key).and_then(Value::as_bool).unwrap_or(false);
    WatchTrack {
        index: number(stream, "Index").unwrap_or(0.0),
        label: track_label(stream),
        line: track_line(track_label(stream).as_deref()),
        language: text(stream, "Language").map(str::to_lowercase),
        codec: text(stream, "Codec").map(str::to_lowercase),
        external: flag("IsExternal"),
        forced: flag("IsForced"),
        default: flag("IsDefault"),
        url,
        native_url,
    }
}

pub fn audio_tracks(streams: &[Value]) -> Vec<WatchTrack> {
    of_type(streams, "Audio")
        .map(|stream| track(stream, None, None))
        .collect()
}

pub fn subtitle_tracks(
    streams: &[Value],
    addressing: &MediaAddressing,
    item_id: &str,
    media_source_id: &str,
) -> Vec<WatchTrack> {
    of_type(streams, "Subtitle")
        .map(|stream| {
            let index = number(stream, "Index").unwrap_or(0.0);
            let codec = text(stream, "Codec");
            let native = (!is_bitmap_subtitle(codec)).then(|| {
                let format = native_sub_format(codec).as_str();
                addressing.subtitle_url(item_id, media_source_id, index, format)
            });
            track(
                stream,
                Some(addressing.subtitle_url(item_id, media_source_id, index, "vtt")),
                native,
            )
        })
        .collect()
}

/// Le titre et la ligne d'épisode (`playbackTitles`).
pub fn playback_titles(item: &Value) -> (String, Option<String>) {
    let name = text(item, "Name").unwrap_or("").to_owned();
    if text(item, "Type") != Some("Episode") {
        return (name, None);
    }
    let title = text(item, "SeriesName").map_or_else(|| name.clone(), str::to_owned);
    (title, Some(format!("{} — {name}", episode_code(item))))
}

/// « S01E02 » — le code d'un épisode.
pub(super) fn episode_code(item: &Value) -> String {
    format_episode_code(
        number(item, "ParentIndexNumber"),
        number(item, "IndexNumber"),
        EpisodeCodeStyle::Padded,
    )
}

/// Où reprendre (`resumeStartSeconds`, sans copie locale) : la position de
/// Jellyfin, s'il y en a une.
pub fn resume_start_seconds(item: &Value) -> Option<f64> {
    let ticks = item
        .pointer("/UserData/PlaybackPositionTicks")
        .and_then(Value::as_f64)?;
    (ticks > 0.0).then_some(ticks / TICKS_PER_SECOND)
}

fn has_tags(item: &Value, key: &str) -> bool {
    item.get(key)
        .and_then(Value::as_array)
        .is_some_and(|tags| !tags.is_empty())
}

fn image(addressing: &MediaAddressing, item_id: &str, kind: &str, width: f64, quality: f64) -> Option<String> {
    let request = MediaImageRequest {
        width: Some(width),
        quality: Some(quality),
        ..MediaImageRequest::default()
    };
    addressing.image_url(item_id, kind, &request)
}

/// La vignette d'un épisode dans une liste (240 px) ; rien sans image.
pub(super) fn thumb_url(addressing: &MediaAddressing, item: &Value) -> Option<String> {
    let id = text(item, "Id")?;
    item.pointer("/ImageTags/Primary")?;
    image(addressing, id, "Primary", 240.0, 80.0)
}

/// Le fond du chargement (`buildPosterUrl`) : le titre, son parent, sa série.
pub fn poster_url(addressing: &MediaAddressing, item: &Value) -> Option<String> {
    let id = text(item, "Id")?;
    if has_tags(item, "BackdropImageTags") {
        return image(addressing, id, "Backdrop", 1920.0, 80.0);
    }
    if has_tags(item, "ParentBackdropImageTags")
        && let Some(parent) = text(item, "ParentBackdropItemId")
    {
        return image(addressing, parent, "Backdrop", 1920.0, 80.0);
    }
    text(item, "SeriesId").and_then(|series| image(addressing, series, "Backdrop", 1920.0, 80.0))
}

/// Le logo du titre — le sien, sinon celui de sa série (`resolve_logo_image`, la règle de la fiche) —
/// à la taille et à la qualité que demande la fiche (`logo_url` de `library::detail`) : la même
/// adresse, donc la même image déjà en cache quand on vient de la fiche.
pub fn logo_url(addressing: &MediaAddressing, item: &Value) -> Option<String> {
    let media: MediaItem = serde_json::from_value(item.clone()).ok()?;
    let logo = resolve_logo_image(&media)?;
    let request = MediaImageRequest {
        height: Some(f64::from(LOGO_HEIGHT)),
        quality: Some(f64::from(LOGO_QUALITY)),
        tag: Some(logo.tag),
        ..MediaImageRequest::default()
    };
    addressing.image_url(&logo.id, "Logo", &request)
}

/// La carte d'un épisode voisin (`nextEpisodeCard`).
pub fn episode_card(addressing: &MediaAddressing, next: &Value) -> Option<WatchEpisode> {
    let id = text(next, "Id")?;
    let own = has_tags(next, "BackdropImageTags");
    let parent = has_tags(next, "ParentBackdropImageTags");
    let backdrop_id = match text(next, "Type") {
        Some("Episode") if !own => text(next, "ParentBackdropItemId")
            .or_else(|| text(next, "SeriesId"))
            .unwrap_or(id),
        _ => id,
    };
    let kind = if own || parent { "Backdrop" } else { "Primary" };
    let description = text(next, "Overview").map(strip_overview_html).map(|overview| {
        if overview.chars().count() > CARD_DESCRIPTION_MAX {
            format!("{}…", overview.chars().take(CARD_DESCRIPTION_MAX).collect::<String>())
        } else {
            overview
        }
    });
    Some(WatchEpisode {
        item_id: id.to_owned(),
        title: format!("{} — {}", episode_code(next), text(next, "Name").unwrap_or("")),
        image_url: image(addressing, backdrop_id, kind, 720.0, 85.0),
        description,
    })
}

/// Le texte d'un résumé sans balises (`stripOverviewHtml`, approché : le web
/// passait par `DOMParser`) — `<br>` en espace, entités courantes décodées.
pub fn strip_overview_html(raw: &str) -> String {
    if !raw.contains(['<', '&']) {
        return raw.to_owned();
    }
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for character in raw.chars() {
        match character {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(character),
            _ => {}
        }
    }
    let decoded = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}
