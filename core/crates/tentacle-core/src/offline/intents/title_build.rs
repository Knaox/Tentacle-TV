//! Un titre de Jellyfin (son JSON, tel quel) → l'entrée de la mise en file — portage de
//! `buildEnqueueItem` et de ses aides (`apps/web/src/downloads/downloadTargets.ts`) :
//! extension du conteneur, taille exacte (Original) ou estimée (Allégé), sous-titres texte
//! gardés à côté (externes pour l'Original — les pistes internes sont dans le fichier ;
//! TOUTES pour l'Allégé — le transcodage ne garde pas les sous-titres). Règle PURE.

use serde_json::Value;

use crate::offline::engine::enqueue_types::OfflineEnqueueItemInput;
use crate::offline::engine::subs::OfflineSubtitleSpec;
use crate::offline::rules::variants::estimate_light_size_bytes;

const TEXT_CODECS: &[&str] = &[
    "srt", "subrip", "ass", "ssa", "vtt", "webvtt", "sub", "text", "mov_text",
];

/// Ce que l'utilisateur a choisi pour le lot.
#[derive(Clone, Debug, PartialEq)]
pub struct KeepOptions {
    /// `original` ou `light`.
    pub variant: String,
    pub preset: String,
    pub auto_delete_after_watch: bool,
    pub auto_delete_delay_minutes: i64,
    /// La piste audio à embarquer (Allégé seulement) ; `None` : celle par défaut.
    pub audio_stream_index: Option<i64>,
}

/// Les pistes audio d'un titre (`audioTracks`) : leur index et leur libellé de Jellyfin.
pub fn audio_tracks(item: &Value) -> Vec<(i64, String)> {
    streams(item)
        .into_iter()
        .filter(|s| text(s, "Type") == Some("Audio"))
        .filter_map(|s| {
            let index = int(s, "Index")?;
            let label = text(s, "DisplayTitle")
                .or_else(|| text(s, "Language"))
                .unwrap_or("—")
                .to_owned();
            Some((index, label))
        })
        .collect()
}

fn text<'a>(item: &'a Value, key: &str) -> Option<&'a str> {
    item.get(key).and_then(Value::as_str).filter(|value| !value.is_empty())
}

fn source(item: &Value) -> Option<&Value> {
    item.get("MediaSources")
        .and_then(Value::as_array)
        .and_then(|list| list.first())
}

fn streams(item: &Value) -> Vec<&Value> {
    source(item)
        .and_then(|source| source.get("MediaStreams"))
        .and_then(Value::as_array)
        .map(|list| list.iter().collect())
        .unwrap_or_default()
}

/// `containerExt` : le premier conteneur annoncé, s'il est sage ; sinon `mkv`.
pub fn container_ext(item: &Value) -> String {
    let container = source(item).and_then(|s| text(s, "Container")).unwrap_or("");
    let first = container.split(',').next().unwrap_or("").trim().to_lowercase();
    let sane = (1..=5).contains(&first.len()) && first.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    if sane { first } else { "mkv".to_owned() }
}

fn side_car_format(codec: &str) -> &'static str {
    match codec.to_lowercase().as_str() {
        "ass" | "ssa" => "ass",
        "vtt" | "webvtt" => "vtt",
        _ => "srt",
    }
}

pub fn lang_tag(stream: &Value) -> String {
    let mut parts = vec![text(stream, "Language").unwrap_or("und").to_lowercase()];
    if stream.get("IsForced").and_then(Value::as_bool) == Some(true) {
        parts.push("forced".to_owned());
    }
    if stream.get("IsHearingImpaired").and_then(Value::as_bool) == Some(true) {
        parts.push("sdh".to_owned());
    }
    parts
        .join("-")
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
        .collect()
}

/// `subtitleSideCars`.
pub fn subtitle_side_cars(item: &Value, variant: &str) -> Vec<OfflineSubtitleSpec> {
    streams(item)
        .into_iter()
        .filter(|s| text(s, "Type") == Some("Subtitle"))
        .filter(|s| TEXT_CODECS.contains(&text(s, "Codec").unwrap_or("").to_lowercase().as_str()))
        .filter(|s| variant != "original" || s.get("IsExternal").and_then(Value::as_bool) == Some(true))
        .filter_map(|s| {
            Some(OfflineSubtitleSpec {
                index: s.get("Index")?.as_f64()?,
                format: side_car_format(text(s, "Codec").unwrap_or("srt")).to_owned(),
                lang_tag: lang_tag(s),
            })
        })
        .collect()
}

fn int(item: &Value, key: &str) -> Option<i64> {
    item.get(key).and_then(Value::as_f64).map(|n| n as i64)
}

/// `buildEnqueueItem` pour UN film ou UN épisode ; `None` sans identifiant.
pub fn enqueue_item_of(item: &Value, options: &KeepOptions) -> Option<OfflineEnqueueItemInput> {
    let item_id = text(item, "Id")?.to_owned();
    let source = source(item);
    let episode = text(item, "Type") == Some("Episode");
    let original = options.variant == "original";
    let exact = source.and_then(|s| int(s, "Size")).filter(|size| *size > 0);
    let runtime_ticks = int(item, "RunTimeTicks");
    let episode_text = |key| {
        if episode {
            text(item, key).map(str::to_owned)
        } else {
            None
        }
    };
    let subtitles = subtitle_side_cars(item, &options.variant);
    Some(OfflineEnqueueItemInput {
        media_source_id: source
            .and_then(|s| text(s, "Id"))
            .map_or_else(|| item_id.clone(), str::to_owned),
        item_id,
        variant: options.variant.clone(),
        preset: (!original).then(|| options.preset.clone()),
        container_ext: if original {
            container_ext(item)
        } else {
            "mp4".to_owned()
        },
        expected_size: if original { exact } else { None },
        estimated_size: if original {
            exact
        } else {
            estimate_light_size_bytes(runtime_ticks.map(|t| t as f64), &options.preset).map(|b| b as i64)
        },
        kind: if episode { "episode" } else { "movie" }.to_owned(),
        series_id: episode_text("SeriesId"),
        season_id: episode_text("SeasonId"),
        library_id: None,
        runtime_ticks,
        title: text(item, "Name").map(str::to_owned),
        series_name: episode_text("SeriesName"),
        index_number: if episode { int(item, "IndexNumber") } else { None },
        parent_index_number: if episode { int(item, "ParentIndexNumber") } else { None },
        auto_delete_after_watch: options.auto_delete_after_watch,
        auto_delete_delay_minutes: Some(options.auto_delete_delay_minutes),
        audio_stream_index: if original { None } else { options.audio_stream_index },
        burn_subtitle_index: None,
        subtitles: Some(subtitles),
    })
}

/// La taille d'un lot telle que le dialogue l'affiche (`batchSizeBytes`) ; `None` : inconnue.
pub fn batch_size_bytes(items: &[Value], options: &KeepOptions) -> Option<i64> {
    let sizes: Vec<i64> = items
        .iter()
        .filter_map(|item| {
            if options.variant == "original" {
                source(item).and_then(|s| int(s, "Size"))
            } else {
                estimate_light_size_bytes(int(item, "RunTimeTicks").map(|t| t as f64), &options.preset)
                    .map(|b| b as i64)
            }
        })
        .filter(|size| *size > 0)
        .collect();
    (!sizes.is_empty()).then(|| sizes.iter().sum())
}

/// La taille d'un lot telle qu'on la lit (« 1,4 Go », « 820 Mo » ; « 1.4 GB » en anglais).
pub fn size_text(bytes: i64, lang: &str) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = MB * 1024.0;
    let english = lang.starts_with("en");
    let value = bytes.max(0) as f64;
    if value < GB {
        let mb = (value / MB).round().max(1.0);
        return format!("{mb} {}", if english { "MB" } else { "Mo" });
    }
    let gb = format!("{:.1}", value / GB);
    let gb = if english { gb } else { gb.replace('.', ",") };
    format!("{gb} {}", if english { "GB" } else { "Go" })
}
