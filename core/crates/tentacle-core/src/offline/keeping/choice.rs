//! UN CHOIX de la feuille, en entrées de la mise en file : la version, la piste audio, les sous-titres. PUR.
//!
//! Les sous-titres gardés à côté suivent le lecteur qui lira le fichier : une piste EXTERNE garde son format (l'ASS avec
//! ses styles) ; une piste INTÉGRÉE n'a de fichier à elle que si le lecteur du système lira le média — le lecteur avancé
//! la lit dans le média même, un second exemplaire la doublerait.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::device::OfflineKeepDevice;
use super::{codec, flag, language, streams, whole};
use crate::offline::engine::enqueue_types::OfflineEnqueueItemInput;
use crate::offline::engine::subs::OfflineSubtitleSpec;
use crate::offline::intents::title_build::{KeepOptions, container_ext, enqueue_item_of, lang_tag};

const TEXT_SUBTITLES: [&str; 9] = [
    "srt", "subrip", "ass", "ssa", "vtt", "webvtt", "sub", "text", "mov_text",
];
pub(super) const IMAGE_SUBTITLES: [&str; 6] =
    ["pgs", "pgssub", "hdmv_pgs_subtitle", "dvdsub", "dvd_subtitle", "vobsub"];

/// Ce que l'utilisateur a choisi dans la feuille.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeepChoice {
    /// `original`, ou un palier de l'Allégé (`OfflineKeepVersion.id`).
    pub version: String,
    /// La piste (son index) ou la langue du lot (`fra`) que l'Allégé embarque ; absente : celle d'office.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub audio: Option<String>,
    /// La piste image à incruster (Allégé, un titre seul).
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub burn_subtitle: Option<i64>,
    /// Supprimer après visionnage, tant de minutes plus tard (0 : aussitôt) ; absent : garder.
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub delete_after_minutes: Option<i64>,
}

/// La piste audio que l'Allégé embarquera : le transcodage de Jellyfin n'en sort jamais qu'une.
pub(super) fn kept_audio<'a>(item: &'a Value, wanted: Option<&str>) -> Option<&'a Value> {
    let tracks: Vec<&Value> = streams(item, "Audio")
        .filter(|stream| whole(stream, "Index").is_some())
        .collect();
    let chosen = wanted.and_then(|wanted| {
        tracks
            .iter()
            .find(|stream| whole(stream, "Index").is_some_and(|index| index.to_string() == wanted))
            .or_else(|| tracks.iter().find(|stream| language(stream).as_deref() == Some(wanted)))
    });
    chosen
        .or_else(|| tracks.iter().find(|stream| flag(stream, "IsDefault")))
        .or(tracks.first())
        .copied()
}

fn side_cars(item: &Value, container: &str, device: OfflineKeepDevice) -> Vec<OfflineSubtitleSpec> {
    let embedded_too = device.system_player_opens(container);
    streams(item, "Subtitle")
        .filter(|stream| TEXT_SUBTITLES.contains(&codec(stream).as_str()))
        .filter_map(|stream| {
            let format = match (flag(stream, "IsExternal"), codec(stream).as_str()) {
                (true, "ass" | "ssa") => "ass",
                (true, "vtt" | "webvtt") => "vtt",
                (true, _) => "srt",
                (false, _) if embedded_too => "vtt",
                (false, _) => return None,
            };
            Some(OfflineSubtitleSpec {
                index: stream.get("Index")?.as_f64()?,
                format: format.to_owned(),
                lang_tag: lang_tag(stream),
            })
        })
        .collect()
}

/// Un film ou un épisode, prêt pour la file.
pub fn entry_of(
    item: &Value,
    choice: &OfflineKeepChoice,
    device: OfflineKeepDevice,
) -> Option<OfflineEnqueueItemInput> {
    let original = choice.version == "original";
    let options = KeepOptions {
        variant: if original { "original" } else { "light" }.to_owned(),
        preset: choice.version.clone(),
        auto_delete_after_watch: choice.delete_after_minutes.is_some(),
        auto_delete_delay_minutes: choice.delete_after_minutes.unwrap_or(0).max(0),
        // Sans demande, le serveur prend la sienne : on ne la nomme pas.
        audio_stream_index: choice
            .audio
            .as_deref()
            .and_then(|wanted| kept_audio(item, Some(wanted)))
            .and_then(|stream| whole(stream, "Index")),
    };
    let container = if original {
        container_ext(item)
    } else {
        "mp4".to_owned()
    };
    Some(OfflineEnqueueItemInput {
        burn_subtitle_index: choice.burn_subtitle.filter(|_| !original),
        subtitles: Some(side_cars(item, &container, device)),
        ..enqueue_item_of(item, &options)?
    })
}
