//! « INFOS TECHNIQUES » de la fiche (`TechInfo.tsx`) : la vidéo (« H264 1440×1080 », et sa plage si
//! elle n'est pas SDR), chaque piste audio (son nom affiché, sinon son codec ; sa langue ; son canal
//! « 5.1 »), et le nombre de sous-titres. Rien sans vidéo ni piste audio.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaStream;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheTechAudio")]
pub struct FicheTechAudio {
    /// `DisplayTitle`, sinon le codec en capitales.
    pub label: String,
    /// La langue telle que Jellyfin la dit (« eng »), à montrer en capitales.
    pub language: Option<String>,
    /// « 7.1 », « 5.1 », « 2.0 ».
    pub channels: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheTech")]
pub struct FicheTech {
    /// « H264 1440×1080 ».
    pub video: Option<String>,
    /// La plage d'une vidéo qui n'est pas SDR (« HDR10 », « DOVI »).
    pub range: Option<String>,
    pub audio: Vec<FicheTechAudio>,
    pub subtitles: i64,
}

fn kind_is(stream: &MediaStream, kind: &str) -> bool {
    stream.r#type.as_deref() == Some(kind)
}

/// `TechInfo` ; `None` : rien à montrer (le bouton ne paraît pas).
pub fn fiche_tech(streams: &[MediaStream]) -> Option<FicheTech> {
    let video = streams.iter().find(|stream| kind_is(stream, "Video"));
    let audio: Vec<FicheTechAudio> = streams
        .iter()
        .filter(|stream| kind_is(stream, "Audio"))
        .map(|stream| FicheTechAudio {
            label: stream
                .display_title
                .clone()
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| stream.codec.clone().unwrap_or_default().to_uppercase()),
            language: stream.language.clone().filter(|language| !language.is_empty()),
            channels: stream.channels.map(|channels| match channels {
                8.. => "7.1".to_owned(),
                6..=7 => "5.1".to_owned(),
                other => format!("{other}.0"),
            }),
        })
        .collect();
    if video.is_none() && audio.is_empty() {
        return None;
    }
    let size = |stream: &MediaStream| {
        let (width, height) = (stream.width.unwrap_or_default(), stream.height.unwrap_or_default());
        format!("{width}×{height}")
    };
    Some(FicheTech {
        video: video.map(|stream| {
            format!(
                "{} {}",
                stream.codec.clone().unwrap_or_default().to_uppercase(),
                size(stream)
            )
        }),
        range: video
            .and_then(|stream| stream.video_range_type.as_ref())
            .and_then(|range| range.as_text())
            .filter(|range| *range != "SDR" && !range.is_empty())
            .map(str::to_owned),
        audio,
        subtitles: streams.iter().filter(|stream| kind_is(stream, "Subtitle")).count() as i64,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn la_video_les_pistes_audio_et_le_compte_des_sous_titres() {
        let streams: Vec<MediaStream> = serde_json::from_value(json!([
            { "Type": "Video", "Codec": "h264", "Width": 1440, "Height": 1080, "VideoRangeType": "SDR" },
            { "Type": "Audio", "Codec": "aac", "Language": "eng", "Channels": 2 },
            { "Type": "Audio", "DisplayTitle": "Français - Dolby Digital+ - 5.1", "Codec": "eac3", "Channels": 6 },
            { "Type": "Subtitle" },
            { "Type": "Subtitle" },
        ]))
        .expect("des flux");
        let tech = fiche_tech(&streams).expect("des infos");
        assert_eq!(tech.video.as_deref(), Some("H264 1440×1080"));
        assert_eq!(tech.range, None);
        assert_eq!(tech.audio[0].label, "AAC");
        assert_eq!(tech.audio[0].channels.as_deref(), Some("2.0"));
        assert_eq!(tech.audio[1].label, "Français - Dolby Digital+ - 5.1");
        assert_eq!(tech.subtitles, 2);
        assert_eq!(fiche_tech(&[]), None);
    }
}
